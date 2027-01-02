//! The service as a whole: the real program, with a script for a microphone, a
//! socket of our own for margo, and a small web server for an engine.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use serde_json::Value;

const PATIENCE: Duration = Duration::from_secs(20);

struct Scene {
    dir: tempfile::TempDir,
    service: Child,
    /// What margo says about keys.
    margo: Sender<&'static str>,
    watcher: BufReader<UnixStream>,
}

/// Answers every request with `text`, after `wait`.
fn engine(text: &'static str, wait: Duration) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut reader = BufReader::new(stream.unwrap());
            let mut length = 0;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if let Some(value) = line.to_lowercase().strip_prefix("content-length:") {
                    length = value.trim().parse().unwrap();
                }
                if line.trim().is_empty() {
                    break;
                }
            }
            reader.read_exact(&mut vec![0; length]).unwrap();
            std::thread::sleep(wait);
            let body = serde_json::json!({ "text": text }).to_string();
            let length = body.len();
            let _ = write!(
                reader.get_mut(),
                "HTTP/1.1 200 OK\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
            );
        }
    });
    address
}

/// One connection that asks for the hold keys, and is told what the test says.
fn margo(path: &Path) -> Sender<&'static str> {
    let listener = UnixListener::bind(path).unwrap();
    let (send, says): (Sender<&'static str>, Receiver<&'static str>) = mpsc::channel();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut asked = String::new();
        BufReader::new(stream.try_clone().unwrap())
            .read_line(&mut asked)
            .unwrap();
        assert_eq!(asked, "watch hold-key Alt_R ISO_Level3_Shift\n");
        let first = r#"{"hold_key":{"keys":["Alt_R"],"unknown":[]}}"#;
        writeln!(stream, "{first}").unwrap();
        for state in says {
            let frame = format!(r#"{{"hold_key":{{"key":"Alt_R","state":"{state}"}}}}"#);
            if writeln!(stream, "{frame}").is_err() {
                return;
            }
        }
    });
    send
}

impl Scene {
    fn new(settings: &str, wait: Duration) -> Scene {
        let dir = tempfile::tempdir().unwrap();
        let path = |name: &str| dir.path().join(name);
        for name in ["bin", "config/margo", "data", "run/margo"] {
            std::fs::create_dir_all(path(name)).unwrap();
        }
        let program = |name: &str, script: &str| {
            margo_fs::test_program::write(&path("bin").join(name), script).unwrap();
        };
        // Two seconds of sound, and then an open microphone.
        program(
            "parec",
            "#!/bin/sh\nhead -c 64000 /dev/zero\nexec sleep 60\n",
        );
        program(
            "wl-copy",
            &format!("#!/bin/sh\ncat > {}\n", path("clipboard").display()),
        );
        // The speakers: what is asked of them, and what they were told.
        let told = path("speakers").display().to_string();
        let pactl = [
            "#!/bin/sh",
            "case $1 in",
            "get-default-sink) echo out ;;",
            "get-sink-mute) echo 'Mute: no' ;;",
            &format!("*) echo \"$@\" >> {told} ;;"),
            "esac\n",
        ];
        program("pactl", &pactl.join("\n"));
        let address = engine("Merhaba dünya.", wait);
        // What a test adds goes on in the last table, or begins one of its own.
        let settings = [
            "language = \"tr\"",
            "[hearing]",
            "engine = \"custom\"",
            "[addresses]",
            &format!("custom = \"{address}\""),
            "[text]",
            "deliver = \"copy\"",
            "[keys]",
            "hold = \"RightAlt\"",
            "[recording]",
            "skip_silent = false",
            settings,
        ]
        .join("\n");
        std::fs::write(path("config/margo/mdikte.toml"), settings).unwrap();
        let margo = margo(&path("margo.sock"));
        let service = Command::new(env!("CARGO_BIN_EXE_mdikte"))
            .arg("run")
            .env_clear()
            .env("PATH", format!("{}:/usr/bin:/bin", path("bin").display()))
            .env("HOME", dir.path())
            .env("XDG_CONFIG_HOME", path("config"))
            .env("XDG_DATA_HOME", path("data"))
            .env("XDG_RUNTIME_DIR", path("run"))
            .env("MARGO_SOCKET", path("margo.sock"))
            .env("DBUS_SESSION_BUS_ADDRESS", "unix:path=/nonexistent")
            .stdin(Stdio::null())
            .spawn()
            .unwrap();
        let socket = path("run/margo/mdikte.sock");
        let began = Instant::now();
        let stream = loop {
            match mdikte::service::connect(&socket, "watch") {
                Ok(stream) => break stream,
                Err(why) => assert!(began.elapsed() < PATIENCE, "{why}"),
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        stream.set_read_timeout(Some(PATIENCE)).unwrap();
        let mut scene = Scene {
            dir,
            service,
            margo,
            watcher: BufReader::new(stream),
        };
        scene.until(|frame| frame["status"]["keys"] == true);
        scene
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn ask(&self, request: &str) -> Value {
        mdikte::service::ask(&self.path("run/margo/mdikte.sock"), request).unwrap()
    }

    /// Read what the service tells until `wanted` comes.
    fn until(&mut self, wanted: impl Fn(&Value) -> bool) -> Value {
        loop {
            let mut line = String::new();
            self.watcher.read_line(&mut line).expect("a frame in time");
            let frame = serde_json::from_str(&line).expect("json");
            if wanted(&frame) {
                return frame;
            }
        }
    }

    fn until_state(&mut self, state: &str) {
        self.until(|frame| frame["status"]["state"] == state);
    }

    /// Until two seconds have been said.
    fn speak(&mut self) {
        self.until(|frame| frame["seconds"].as_f64().is_some_and(|s| s >= 1.9));
    }

    fn history(&self) -> Vec<mdikte::store::Row> {
        mdikte::store::Store::new(&self.path("data/margo/mdikte")).history()
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let _ = self.service.kill();
        let _ = self.service.wait();
    }
}

#[test]
fn a_key_held_down_becomes_a_text() {
    let mut scene = Scene::new("", Duration::ZERO);
    scene.margo.send("down").unwrap();
    scene.until_state("recording");
    scene.speak();
    scene.margo.send("up").unwrap();
    scene.until_state("busy");
    let notice = scene.until(|frame| frame.get("notice").is_some());
    assert_eq!(notice["notice"]["kind"], "done");
    assert_eq!(notice["notice"]["text"], "Merhaba dünya.");
    scene.until_state("idle");
    let clipboard = std::fs::read_to_string(scene.path("clipboard")).unwrap();
    assert_eq!(clipboard, "Merhaba dünya.");
    let rows = scene.history();
    assert_eq!((rows.len(), rows[0].seconds), (1, 2.0));
    assert_eq!(rows[0].heard_by, "custom");
}

#[test]
fn a_character_typed_with_the_key_is_no_dictation() {
    let mut scene = Scene::new("", Duration::ZERO);
    scene.margo.send("down").unwrap();
    scene.until_state("recording");
    scene.margo.send("typed").unwrap();
    scene.margo.send("up").unwrap();
    scene.until_state("idle");
    assert!(scene.history().is_empty());
    assert_eq!(scene.ask("stop")["ok"], false);
}

#[test]
fn a_recording_can_start_while_the_last_text_is_made_and_be_called_off() {
    let mut scene = Scene::new("", Duration::from_millis(700));
    assert_eq!(scene.ask("toggle")["ok"], true);
    scene.speak();
    // The same press, delivered twice, changes nothing.
    assert_eq!(scene.ask("stop")["ok"], true);
    assert_eq!(scene.ask("start")["ok"], true);
    scene.until_state("recording");
    assert_eq!(scene.ask("cancel")["ok"], true);
    // The first one still comes.
    scene.until(|frame| frame["notice"]["kind"] == "done");
    assert_eq!(scene.history().len(), 1);

    assert_eq!(scene.ask("start")["ok"], true);
    scene.speak();
    assert_eq!(scene.ask("stop")["ok"], true);
    assert_eq!(scene.ask("cancel")["ok"], true);
    scene.until_state("idle");
    assert_eq!(scene.history().len(), 1);
}

#[test]
fn what_is_picked_counts_and_is_remembered() {
    let settings = "[editing]\nenabled = true\nengine = \"deepseek\"\n";
    let mut scene = Scene::new(settings, Duration::ZERO);
    assert_eq!(scene.ask("length short")["ok"], false);
    scene.ask("start");
    scene.until(|frame| frame["status"]["choices"]["length"] == "normal");
    assert_eq!(scene.ask("length endless")["ok"], false);
    assert_eq!(scene.ask("formality formal")["ok"], true);
    scene.until(|frame| frame["status"]["choices"]["formality"] == "formal");
    scene.speak();
    scene.ask("stop");
    // That engine cannot edit yet: the text comes all the same, with a word
    // about it.
    let notice = scene.until(|frame| frame.get("notice").is_some());
    assert_eq!(notice["notice"]["kind"], "warning");
    assert_eq!(scene.history()[0].text, "Merhaba dünya.");
    let written = std::fs::read_to_string(scene.path("config/margo/mdikte.toml")).unwrap();
    assert!(written.contains("formality = \"formal\""), "{written}");
}

#[test]
fn a_second_one_does_not_take_the_place_of_the_first() {
    let scene = Scene::new("", Duration::ZERO);
    let second = Command::new(env!("CARGO_BIN_EXE_mdikte"))
        .arg("run")
        .env("XDG_RUNTIME_DIR", scene.path("run"))
        .env("XDG_CONFIG_HOME", scene.path("config"))
        .env("XDG_DATA_HOME", scene.path("data"))
        .output()
        .unwrap();
    assert!(!second.status.success());
    assert!(String::from_utf8_lossy(&second.stderr).contains("running already"));
    assert_eq!(scene.ask("status")["state"], "idle");
    assert_eq!(scene.ask("dance")["ok"], false);
    assert_eq!(scene.ask("quit")["ok"], true);
}

#[test]
fn the_speakers_are_silent_while_somebody_speaks_and_come_back() {
    let mut scene = Scene::new("mute_output = true\n", Duration::ZERO);
    scene.ask("start");
    scene.speak();
    scene.ask("stop");
    scene.until_state("idle");
    // The answer comes when everything is put away, which systemd waits for.
    assert_eq!(scene.ask("quit")["ok"], true);
    let asked = std::fs::read_to_string(scene.path("speakers")).unwrap();
    assert_eq!(asked, "set-sink-mute out 1\nset-sink-mute out 0\n");
}

#[test]
fn a_file_is_written_down_next_to_it_while_a_dictation_goes_on() {
    if !margo_fs::path::on_path("ffmpeg") {
        return;
    }
    let mut scene = Scene::new("", Duration::ZERO);
    let source = scene.path("iki kelime.wav");
    std::fs::write(&source, mdikte::record::wav(&[1, 20].repeat(16_000), 1)).unwrap();
    let asked = scene.ask(&format!("file plain raw text {}", source.display()));
    assert_eq!(asked["ok"], true, "{asked}");
    let text = scene.path("iki kelime.txt");
    let deadline = Instant::now() + Duration::from_secs(20);
    while !text.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    scene.until_state("idle");
    assert_eq!(std::fs::read_to_string(text).unwrap(), "Merhaba dünya.\n");
    assert_eq!(scene.ask("file plain raw text /no/such/file")["ok"], false);
    assert_eq!(scene.ask("meeting stop")["ok"], false);
}

#[test]
fn a_recording_says_what_it_is_for() {
    let scene = Scene::new("", Duration::ZERO);
    scene.ask("command");
    assert_eq!(scene.ask("status")["purpose"], "command");
    scene.ask("cancel");
    assert_eq!(scene.ask("status")["purpose"], "");
    assert_eq!(scene.ask("new-conversation")["ok"], true);
}
