//! Services tab, pure half: unit-name validation, the fixed systemctl /
//! pkexec argvs, and parsing `systemctl show` into a state per unit.
//!
//! Nothing here runs a process; `services_tab.rs` does, always with an
//! argv built by [`action_argv`] / [`show_argv`] from a name that passed
//! [`validate_unit`] (never through a shell).

/// Longest unit name systemd accepts (UNIT_NAME_MAX).
pub(crate) const UNIT_NAME_MAX: usize = 255;

/// Unit types systemctl knows; a name without one means `.service`.
const UNIT_TYPES: [&str; 11] = [
    "service",
    "socket",
    "target",
    "timer",
    "mount",
    "automount",
    "path",
    "swap",
    "slice",
    "scope",
    "device",
];

/// Where a unit lives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scope {
    /// System manager: start/stop/restart through pkexec.
    System,
    /// `systemctl --user`: no authorization.
    User,
}

/// What a row button asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Verb {
    Start,
    Stop,
    Restart,
}

impl Verb {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Verb::Start => "start",
            Verb::Stop => "stop",
            Verb::Restart => "restart",
        }
    }
}

/// Check and normalise a unit name: trimmed, only `[A-Za-z0-9@_.:-]`, no
/// `..`, no leading `-` (it would read as an option) or `.`, at most
/// [`UNIT_NAME_MAX`] bytes. A name without a known unit type gets
/// `.service`.
pub(crate) fn validate_unit(raw: &str) -> Result<String, &'static str> {
    let name = raw.trim();
    if name.is_empty() {
        return Err("Enter a unit name, e.g. sshd.service.");
    }
    if !name
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'@' | b'_' | b'.' | b':' | b'-'))
    {
        return Err("A unit name may only contain letters, digits and @ _ . : -");
    }
    if name.contains("..") {
        return Err("A unit name may not contain \"..\".");
    }
    if name.starts_with('-') || name.starts_with('.') {
        return Err("A unit name may not start with - or .");
    }
    let has_type = name
        .rsplit_once('.')
        .is_some_and(|(stem, ty)| !stem.is_empty() && UNIT_TYPES.contains(&ty));
    let full = if has_type {
        name.to_string()
    } else {
        format!("{name}.service")
    };
    if full.len() > UNIT_NAME_MAX {
        return Err("That unit name is too long.");
    }
    if full.contains("@.") {
        return Err("A template unit (name@.service) needs an instance, e.g. name@foo.service.");
    }
    Ok(full)
}

/// Argv to start / stop / restart a validated unit. System units go
/// through `pkexec systemctl <verb> <unit>`; user units through
/// `systemctl --user <verb> <unit>`.
pub(crate) fn action_argv(scope: Scope, verb: Verb, unit: &str) -> Vec<String> {
    let mut argv: Vec<String> = match scope {
        Scope::System => vec!["pkexec".into(), "systemctl".into()],
        Scope::User => vec!["systemctl".into(), "--user".into()],
    };
    argv.push(verb.as_str().into());
    argv.push(unit.into());
    argv
}

/// Properties [`parse_show`] reads, in `--property=` form.
const SHOW_PROPS: &str = "--property=Id,Description,LoadState,ActiveState,SubState";

/// Argv reading the state of validated units (never privileged).
pub(crate) fn show_argv(scope: Scope, units: &[String]) -> Vec<String> {
    let mut argv: Vec<String> = vec!["systemctl".into()];
    if scope == Scope::User {
        argv.push("--user".into());
    }
    argv.push("show".into());
    argv.push(SHOW_PROPS.into());
    argv.push("--".into());
    argv.extend(units.iter().cloned());
    argv
}

/// The state dot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Health {
    Active,
    /// activating / deactivating / reloading.
    Changing,
    Inactive,
    Failed,
    /// No such unit installed.
    NotFound,
}

impl Health {
    /// Severity class (DESIGN.md §2) for the dot.
    pub(crate) fn css(self) -> &'static str {
        match self {
            Health::Active => "calm",
            Health::Changing => "warn",
            Health::Failed | Health::NotFound => "danger",
            Health::Inactive => "dim",
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Health::Active => "running",
            Health::Changing => "changing",
            Health::Inactive => "stopped",
            Health::Failed => "failed",
            Health::NotFound => "not installed",
        }
    }

    /// Start (true) or Stop (false) is the main button.
    pub(crate) fn offers_start(self) -> bool {
        matches!(self, Health::Inactive | Health::Failed)
    }
}

/// One unit as `systemctl show` reports it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct UnitState {
    pub id: String,
    pub description: String,
    pub load: String,
    pub active: String,
    pub sub: String,
}

impl UnitState {
    pub(crate) fn health(&self) -> Health {
        if self.load == "not-found" || self.load.is_empty() {
            return Health::NotFound;
        }
        match self.active.as_str() {
            "active" => Health::Active,
            "failed" => Health::Failed,
            "activating" | "deactivating" | "reloading" | "refreshing" => Health::Changing,
            _ => Health::Inactive,
        }
    }
}

/// Parse `systemctl show` output: one `Key=Value` block per unit, blocks
/// separated by a blank line, in the order the units were asked for.
pub(crate) fn parse_show(out: &str) -> Vec<UnitState> {
    let mut units = Vec::new();
    let mut cur = UnitState::default();
    let mut any = false;
    for line in out.lines().chain(std::iter::once("")) {
        if line.trim().is_empty() {
            if any {
                units.push(std::mem::take(&mut cur));
                any = false;
            }
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        any = true;
        let v = v.to_string();
        match k {
            "Id" => cur.id = v,
            "Description" => cur.description = v,
            "LoadState" => cur.load = v,
            "ActiveState" => cur.active = v,
            "SubState" => cur.sub = v,
            _ => {}
        }
    }
    units
}

/// Match parsed states back to the asked-for units by `Id` (falls back to
/// position when an Id is missing). Units with no block are `NotFound`.
pub(crate) fn states_for(units: &[String], parsed: &[UnitState]) -> Vec<UnitState> {
    units
        .iter()
        .enumerate()
        .map(|(i, u)| {
            parsed
                .iter()
                .find(|s| &s.id == u)
                .or_else(|| parsed.get(i).filter(|s| s.id.is_empty()))
                .cloned()
                .unwrap_or_else(|| UnitState {
                    id: u.clone(),
                    ..UnitState::default()
                })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_names_are_normalised() {
        assert_eq!(validate_unit("sshd").unwrap(), "sshd.service");
        assert_eq!(validate_unit(" incus.service ").unwrap(), "incus.service");
        assert_eq!(validate_unit("docker.socket").unwrap(), "docker.socket");
        assert_eq!(
            validate_unit("syncthing@kenan.service").unwrap(),
            "syncthing@kenan.service"
        );
        assert!(
            validate_unit("systemd-fsck@dev-disk-by\\x2duuid").is_err(),
            "backslash escapes are not allowed"
        );
        assert!(validate_unit("getty@.service").is_err(), "bare template");
        assert!(validate_unit("getty@").is_err(), "bare template");
        assert_eq!(
            validate_unit("actions.runner.org-repo.host").unwrap(),
            "actions.runner.org-repo.host.service"
        );
        assert_eq!(validate_unit("a:b_c-d").unwrap(), "a:b_c-d.service");
    }

    #[test]
    fn hostile_names_are_rejected() {
        for bad in [
            "",
            "   ",
            "--help",
            "-H",
            "../etc/passwd",
            "a..service",
            ".hidden",
            "foo bar",
            "foo;reboot",
            "foo$(id)",
            "foo`id`",
            "foo|bar",
            "foo/bar",
            "foo\nbar",
            "foo\0bar",
            "ünit",
            "foo*",
            "foo?",
            "foo[1]",
            "'foo'",
        ] {
            assert!(validate_unit(bad).is_err(), "{bad:?} must be rejected");
        }
        assert!(validate_unit(&"a".repeat(260)).is_err());
        assert!(validate_unit(&"a".repeat(240)).is_ok());
    }

    #[test]
    fn argvs_are_fixed() {
        assert_eq!(
            action_argv(Scope::System, Verb::Restart, "sshd.service"),
            ["pkexec", "systemctl", "restart", "sshd.service"]
        );
        assert_eq!(
            action_argv(Scope::User, Verb::Stop, "syncthing.service"),
            ["systemctl", "--user", "stop", "syncthing.service"]
        );
        assert_eq!(
            action_argv(Scope::User, Verb::Start, "x.service")[2],
            "start"
        );
        let units = vec!["a.service".to_string(), "b.socket".to_string()];
        assert_eq!(
            show_argv(Scope::User, &units),
            [
                "systemctl",
                "--user",
                "show",
                SHOW_PROPS,
                "--",
                "a.service",
                "b.socket"
            ]
        );
        assert_eq!(show_argv(Scope::System, &units)[1], "show");
    }

    const SHOW: &str = "Id=sshd.service\nDescription=OpenSSH Daemon\nLoadState=loaded\n\
ActiveState=active\nSubState=running\n\nId=incus.service\nDescription=Incus\n\
LoadState=loaded\nActiveState=failed\nSubState=failed\n\nId=nope.service\n\
Description=nope.service\nLoadState=not-found\nActiveState=inactive\nSubState=dead\n\n\
Id=syncthing.service\nDescription=Syncthing\nLoadState=loaded\nActiveState=activating\n\
SubState=start\n\nId=cups.service\nDescription=CUPS\nLoadState=loaded\n\
ActiveState=inactive\nSubState=dead\n";

    #[test]
    fn show_output_maps_to_health() {
        let parsed = parse_show(SHOW);
        assert_eq!(parsed.len(), 5);
        let h: Vec<Health> = parsed.iter().map(UnitState::health).collect();
        assert_eq!(
            h,
            [
                Health::Active,
                Health::Failed,
                Health::NotFound,
                Health::Changing,
                Health::Inactive
            ]
        );
        assert_eq!(parsed[0].description, "OpenSSH Daemon");
        assert!(Health::Failed.offers_start());
        assert!(Health::Inactive.offers_start());
        assert!(!Health::Active.offers_start());
        assert_eq!(Health::Failed.css(), "danger");
        assert_eq!(Health::Active.css(), "calm");
    }

    #[test]
    fn states_are_matched_by_id_and_missing_ones_are_not_found() {
        let parsed = parse_show(SHOW);
        let asked = vec![
            "cups.service".to_string(),
            "sshd.service".to_string(),
            "gone.service".to_string(),
        ];
        let s = states_for(&asked, &parsed);
        assert_eq!(s[0].id, "cups.service");
        assert_eq!(s[1].health(), Health::Active);
        assert_eq!(s[2].health(), Health::NotFound);
        assert!(parse_show("").is_empty());
    }
}
