//! The Wi-Fi page's view of NetworkManager: the networks in reach, and joining
//! one of them.

use mshell_utils::hotspot::split_terse;
use tokio::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Network {
    pub ssid: String,
    /// Percent.
    pub signal: u8,
    pub secured: bool,
    pub active: bool,
}

/// The networks in reach. Without `rescan` it is what NetworkManager saw last,
/// which is there at once.
pub(crate) async fn list(rescan: bool) -> Vec<Network> {
    let out = Command::new("nmcli")
        .args(["-t", "-f", "IN-USE,SIGNAL,SECURITY,SSID"])
        .args(["device", "wifi", "list", "--rescan"])
        .arg(if rescan { "yes" } else { "no" })
        .output()
        .await;
    out.map(|o| parse(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default()
}

/// One line per network name, the one in use first, then by strength. A name
/// is heard from several access points, and hidden ones have none.
fn parse(out: &str) -> Vec<Network> {
    let mut networks: Vec<Network> = Vec::new();
    for line in out.lines() {
        let fields = split_terse(line);
        let [in_use, signal, security, ssid] = fields.as_slice() else {
            continue;
        };
        if ssid.trim().is_empty() {
            continue;
        }
        let seen = Network {
            ssid: ssid.clone(),
            signal: signal.parse().unwrap_or(0),
            secured: !matches!(security.trim(), "" | "--"),
            active: in_use == "*",
        };
        match networks.iter_mut().find(|n| n.ssid == seen.ssid) {
            Some(known) => {
                known.signal = known.signal.max(seen.signal);
                known.active |= seen.active;
            }
            None => networks.push(seen),
        }
    }
    networks.sort_by_key(|n| (!n.active, std::cmp::Reverse(n.signal)));
    networks
}

/// Join `ssid`. An empty password uses the saved one, or none. The error is
/// NetworkManager's own sentence.
pub(crate) async fn connect(ssid: &str, password: &str) -> Result<(), String> {
    let mut command = Command::new("nmcli");
    command.args(["device", "wifi", "connect", ssid]);
    if !password.is_empty() {
        command.args(["password", password]);
    }
    match command.output().await {
        Ok(out) if out.status.success() => Ok(()),
        Ok(out) => Err(reason(&String::from_utf8_lossy(&out.stderr))),
        Err(e) => Err(format!("nmcli did not start: {e}")),
    }
}

/// `Error: Connection activation failed: (7) Secrets were required…` without
/// the words that only nmcli needs.
fn reason(stderr: &str) -> String {
    let line = stderr.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let line = line.trim().trim_start_matches("Error: ");
    if line.contains("Secrets were required") || line.contains("property is invalid") {
        "The password was not accepted".to_string()
    } else if line.is_empty() {
        "NetworkManager gave no reason".to_string()
    } else {
        line.trim_end_matches('.').to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_line_per_name_with_the_one_in_use_first() {
        let nets =
            parse(" :90:WPA2:Studio\n*:40:WPA2:Home\n :70:WPA2:Home\n :55::Cafe\n :99:WPA2:\n");
        let seen: Vec<_> = nets
            .iter()
            .map(|n| (n.ssid.as_str(), n.signal, n.secured, n.active))
            .collect();
        assert_eq!(
            seen,
            [
                ("Home", 70, true, true),
                ("Studio", 90, true, false),
                ("Cafe", 55, false, false),
            ]
        );
    }

    #[test]
    fn a_colon_in_a_name_is_part_of_it() {
        assert_eq!(parse(" :50:WPA2:a\\:b\n")[0].ssid, "a:b");
    }

    #[test]
    fn a_refusal_is_said_in_words() {
        assert_eq!(
            reason(
                "Error: Connection activation failed: (7) Secrets were required, but not provided.\n"
            ),
            "The password was not accepted"
        );
        assert_eq!(
            reason("Error: No network with SSID 'x' found.\n"),
            "No network with SSID 'x' found"
        );
        assert_eq!(reason(""), "NetworkManager gave no reason");
    }
}
