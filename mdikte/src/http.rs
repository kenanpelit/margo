//! Requests to the services that hear and edit, and what their failures mean.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::program::Stop;
use crate::text::head;

const AGENT: &str = concat!(
    "mdikte/",
    env!("CARGO_PKG_VERSION"),
    " (+https://github.com/kenanpelit/margo)"
);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub message: String,
    pub status: Option<u16>,
    /// The request was fine and the minute was bad: asking again can help.
    pub retry: bool,
    /// The user called it off.
    pub stopped: bool,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

impl Error {
    pub fn new(message: impl Into<String>) -> Error {
        Error {
            message: message.into(),
            status: None,
            retry: false,
            stopped: false,
        }
    }

    /// Called off by the user.
    pub fn stopped() -> Error {
        Error {
            stopped: true,
            ..Error::new("stopped")
        }
    }

    fn passing(message: impl Into<String>) -> Error {
        Error {
            retry: true,
            ..Error::new(message)
        }
    }

    /// A status other than 200, as something the user can act on.
    fn status(service: &str, status: u16, body: &str) -> Error {
        let message = match status {
            401 | 403 => {
                format!("{service} rejected the API key (HTTP {status}). Check it in Settings.")
            }
            402 => format!("{service} says the account is out of credit (HTTP 402)."),
            429 => {
                format!("{service} is rate limiting you (HTTP 429). Try again in a moment.")
            }
            _ => format!("{service}: HTTP {status}: {}", complaint(body)),
        };
        Error {
            message,
            status: Some(status),
            // What a gateway answers by itself, before or instead of the model.
            retry: matches!(status, 408 | 429 | 500 | 502 | 503 | 504),
            stopped: false,
        }
    }
}

/// The line worth showing out of a failed request's body.
pub fn complaint(body: &str) -> String {
    let short = || head(body, 300).to_string();
    let Ok(payload) = serde_json::from_str::<Value>(body) else {
        return short();
    };
    // Google puts some of its failures into an array.
    let payload = match &payload {
        Value::Array(items) => items.iter().find(|item| item.is_object()),
        other => Some(other),
    };
    match payload.and_then(|payload| payload.get("error")) {
        Some(Value::String(error)) => error.clone(),
        Some(error @ Value::Object(_)) => match error.get("message").and_then(Value::as_str) {
            Some(message) if !message.is_empty() => message.to_string(),
            _ => head(&error.to_string(), 300).to_string(),
        },
        _ => short(),
    }
}

/// One request to a service.
#[derive(Debug, Clone, Copy)]
pub struct Call<'a> {
    /// The name the user knows it by.
    pub service: &'a str,
    pub url: &'a str,
    /// Empty for a server that asks for none.
    pub key: &'a str,
    /// Say which program is asking, for the gateways that list them.
    pub attribution: bool,
    pub timeout: Duration,
    pub stop: &'a Stop,
}

impl Call<'_> {
    pub fn json(&self, body: &Value) -> Result<Value, Error> {
        self.post("application/json", body.to_string().into_bytes())
    }

    pub fn post(&self, content_type: &str, body: Vec<u8>) -> Result<Value, Error> {
        if !self.url.starts_with("http://") && !self.url.starts_with("https://") {
            return Err(Error::new(format!(
                "The address of {} must start with http:// or https://.",
                self.service
            )));
        }
        // The key goes to this address only: ureq drops it on a redirect.
        let mut request = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(10))
            .timeout(self.timeout)
            .user_agent(AGENT)
            .build()
            .post(self.url)
            .set("Content-Type", content_type);
        if !self.key.is_empty() {
            request = request.set("Authorization", &format!("Bearer {}", self.key));
        }
        if self.attribution {
            request = request
                .set("HTTP-Referer", "https://github.com/kenanpelit/margo")
                .set("X-Title", "mdikte");
        }
        // On a thread of its own, which is left behind when the user stops: a
        // blocking read cannot be called off, and nobody should wait for it.
        let (send, answer) = mpsc::channel();
        let service = self.service.to_string();
        thread::spawn(move || {
            let _ = send.send(ask(&service, request, &body));
        });
        let deadline = Instant::now() + self.timeout;
        loop {
            match answer.recv_timeout(Duration::from_millis(50)) {
                Ok(result) => return result,
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(Error::new(format!("{}: no answer", self.service)));
                }
                Err(RecvTimeoutError::Timeout) => {}
            }
            if self.stop.stopped() {
                return Err(Error {
                    stopped: true,
                    ..Error::new("stopped")
                });
            }
            if Instant::now() > deadline {
                let seconds = self.timeout.as_secs();
                return Err(Error::passing(format!(
                    "{}: no answer for {seconds} s.",
                    self.service
                )));
            }
        }
    }
}

fn ask(service: &str, request: ureq::Request, body: &[u8]) -> Result<Value, Error> {
    let dropped = |why: String| Error::passing(format!("Could not connect to {service}: {why}"));
    let response = match request.send_bytes(body) {
        Ok(response) => response,
        Err(ureq::Error::Status(status, response)) => {
            let body = response.into_string().unwrap_or_default();
            return Err(Error::status(service, status, &body));
        }
        Err(ureq::Error::Transport(why)) => return Err(dropped(why.to_string())),
    };
    let body = response
        .into_string()
        .map_err(|why| dropped(why.to_string()))?;
    serde_json::from_str(&body)
        .ok()
        .filter(Value::is_object)
        .ok_or_else(|| Error::new(format!("{service} did not answer in the expected format.")))
}

/// A form with `fields` and the sound as `file`: (content type, body).
pub fn form(fields: &[(&str, &str)], wav: &[u8]) -> (String, Vec<u8>) {
    // Made from the sound, so it cannot occur in it.
    let digest = Sha256::digest(wav);
    let mark = digest[..16]
        .iter()
        .fold(String::from("----mdikte"), |mark, byte| {
            format!("{mark}{byte:02x}")
        });
    let mut body = Vec::with_capacity(wav.len() + 1024);
    for (name, value) in fields.iter().filter(|(_, value)| !value.is_empty()) {
        body.extend_from_slice(
            format!(
                "--{mark}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
            )
            .as_bytes(),
        );
    }
    body.extend_from_slice(
        format!(
            "--{mark}\r\nContent-Disposition: form-data; name=\"file\"; \
             filename=\"dictation.wav\"\r\nContent-Type: audio/x-wav\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(wav);
    body.extend_from_slice(format!("\r\n--{mark}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={mark}"), body)
}

/// A service for one request, for tests: its address, and what it was asked.
#[cfg(test)]
pub(crate) fn service(
    status: u16,
    answer: &'static str,
    after: Duration,
) -> (String, mpsc::Receiver<String>) {
    use std::io::{BufRead, BufReader, Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let (send, asked) = mpsc::channel();
    thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(stream);
        let (mut request, mut length) = (String::new(), 0);
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if let Some(value) = line.to_lowercase().strip_prefix("content-length:") {
                length = value.trim().parse().unwrap();
            }
            request += &line;
            if line.trim().is_empty() {
                break;
            }
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        request += &String::from_utf8_lossy(&body);
        let _ = send.send(request);
        thread::sleep(after);
        let _ = write!(
            reader.get_mut(),
            "HTTP/1.1 {status} x\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}",
            answer.len()
        );
    });
    (address, asked)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call<'a>(url: &'a str, stop: &'a Stop) -> Call<'a> {
        Call {
            service: "Test",
            url,
            key: "secret",
            attribution: false,
            timeout: Duration::from_secs(10),
            stop,
        }
    }

    #[test]
    fn a_request_carries_the_key_and_brings_the_answer() {
        let (url, asked) = service(200, r#"{"text":"hi"}"#, Duration::ZERO);
        let stop = Stop::default();
        let answer = call(&url, &stop)
            .json(&serde_json::json!({"a": 1}))
            .unwrap();
        assert_eq!(answer["text"], "hi");
        let asked = asked.recv().unwrap();
        assert!(asked.contains("Authorization: Bearer secret"), "{asked}");
        assert!(asked.ends_with(r#"{"a":1}"#), "{asked}");
    }

    #[test]
    fn a_failure_says_what_to_do_and_whether_to_ask_again() {
        for (status, words, retry) in [
            (401, "API key", false),
            (402, "credit", false),
            (429, "rate limiting", true),
            (503, "busy", true),
            (400, "busy", false),
        ] {
            let (url, _asked) = service(status, r#"{"error":{"message":"busy"}}"#, Duration::ZERO);
            let error = call(&url, &Stop::default()).json(&Value::Null).unwrap_err();
            assert!(error.message.contains(words), "{error}");
            assert_eq!((error.status, error.retry), (Some(status), retry));
        }
    }

    #[test]
    fn nobody_waits_for_a_request_that_was_called_off() {
        let (url, _asked) = service(200, "{}", Duration::from_secs(5));
        let stop = Stop::default();
        let other = stop.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(100));
            other.stop();
        });
        let began = Instant::now();
        assert!(call(&url, &stop).json(&Value::Null).unwrap_err().stopped);
        assert!(began.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn a_service_that_goes_quiet_is_worth_asking_again() {
        let (url, _asked) = service(200, "{}", Duration::from_secs(5));
        let quiet = Call {
            timeout: Duration::from_millis(200),
            ..call(&url, &Stop::default())
        }
        .json(&Value::Null)
        .unwrap_err();
        assert!(quiet.retry && !quiet.stopped, "{quiet:?}");
    }

    #[test]
    fn only_the_web_is_asked() {
        let error = call("file:///etc/passwd", &Stop::default())
            .json(&Value::Null)
            .unwrap_err();
        assert!(error.message.contains("http://"), "{error}");
    }

    #[test]
    fn a_form_leaves_empty_fields_out() {
        let (kind, body) = form(&[("model", "m"), ("language", "")], b"RIFF");
        let body = String::from_utf8(body).unwrap();
        let mark = kind.split_once("boundary=").unwrap().1;
        assert_eq!(body.matches(mark).count(), 3);
        assert!(body.contains("name=\"model\"\r\n\r\nm\r\n"));
        assert!(!body.contains("language"));
        assert!(body.ends_with(&format!("RIFF\r\n--{mark}--\r\n")));
    }
}
