//! One update round: package managers left out of a single upgrade run
//! (the panel's per-source switches, reset at the next check) and the
//! exact command line the Update button runs, for "copy command".
//!
//! Ports the topgrade-wrapper 1.x "leave a manager out of this update" and
//! "copy the update command" features. Nothing here is saved: a permanent
//! exclusion is the source toggle (`check_repo` / `check_aur` /
//! `check_flatpak`) or topgrade's own config.

use super::{ProbeConfig, Source};
use mshell_config::schema::config::SystemUpdateBackend;

/// `cfg` with the `left_out` sources switched off for this run.
pub(crate) fn without(mut cfg: ProbeConfig, left_out: &[Source]) -> ProbeConfig {
    for s in left_out {
        match s {
            Source::Repo => cfg.repo = false,
            Source::Aur => cfg.aur = false,
            Source::Flatpak => cfg.flatpak = false,
        }
    }
    cfg
}

/// Flip `source` in or out of this round. topgrade runs the official repos
/// and the AUR in one `system` step it cannot split, so with the topgrade
/// backend those two switch together.
pub(crate) fn toggle(left_out: &mut Vec<Source>, source: Source, include: bool, topgrade: bool) {
    let group: &[Source] = match source {
        Source::Repo | Source::Aur if topgrade => &[Source::Repo, Source::Aur],
        _ => std::slice::from_ref(&source),
    };
    for s in group {
        left_out.retain(|x| x != s);
        if !include {
            left_out.push(*s);
        }
    }
}

/// The topgrade steps to skip for `left_out` (`--disable` arguments).
fn topgrade_disables(left_out: &[Source]) -> Vec<&'static str> {
    let mut steps: Vec<&'static str> = Vec::new();
    for s in left_out {
        let step = match s {
            Source::Repo | Source::Aur => "system",
            Source::Flatpak => "flatpak",
        };
        if !steps.contains(&step) {
            steps.push(step);
        }
    }
    steps
}

/// The native terminal steps for the enabled sources, with `has` telling
/// which programs are installed: an AUR helper covers repo + AUR, the AUR
/// alone is `-Sua`, the repos alone plain `pacman -Syu` (or dnf / apt),
/// then `flatpak update`.
pub(crate) fn native_steps(cfg: ProbeConfig, has: impl Fn(&str) -> bool) -> Vec<String> {
    let mut steps: Vec<String> = Vec::new();
    let helper = ["paru", "yay"].into_iter().find(|h| has(h));
    match helper.filter(|_| cfg.aur) {
        Some(h) => steps.push(format!("{h} {}", if cfg.repo { "-Syu" } else { "-Sua" })),
        // Without a helper the AUR cannot be updated; the repos can.
        None if cfg.repo => {
            if let Some(cmd) = [
                ("pacman", "sudo pacman -Syu"),
                ("dnf", "sudo dnf upgrade"),
                ("apt", "sudo apt upgrade"),
            ]
            .into_iter()
            .find_map(|(p, cmd)| has(p).then_some(cmd))
            {
                steps.push(cmd.into());
            }
        }
        None => {}
    }
    if cfg.flatpak && has("flatpak") {
        steps.push("flatpak update".into());
    }
    steps
}

/// The terminal steps the Update button runs for `backend`: topgrade alone
/// (with a `--disable` per left-out step), or [`native_steps`] for `cfg`
/// minus `left_out`. A selected-but-missing topgrade is an error, not a
/// silent fallback.
pub(crate) fn upgrade_steps(
    backend: SystemUpdateBackend,
    cfg: ProbeConfig,
    left_out: &[Source],
    has: impl Fn(&str) -> bool,
) -> Result<Vec<String>, String> {
    match backend {
        SystemUpdateBackend::Native => Ok(native_steps(without(cfg, left_out), has)),
        SystemUpdateBackend::Topgrade if has("topgrade") => {
            let mut cmd = String::from("topgrade");
            for step in topgrade_disables(left_out) {
                cmd.push_str(" --disable ");
                cmd.push_str(step);
            }
            Ok(vec![cmd])
        }
        SystemUpdateBackend::Topgrade => {
            Err("topgrade isn't installed (package topgrade)".to_string())
        }
    }
}

/// One line to paste in a terminal: the steps, each run only when the one
/// before it succeeded.
pub(crate) fn command_line(steps: &[String]) -> String {
    steps.join(" && ")
}

/// "Left out of this update: AUR, Flatpak" (empty when nothing is).
pub(crate) fn left_out_note(left_out: &[Source]) -> String {
    if left_out.is_empty() {
        return String::new();
    }
    let mut names: Vec<&str> = [Source::Repo, Source::Aur, Source::Flatpak]
        .into_iter()
        .filter(|s| left_out.contains(s))
        .map(Source::label)
        .collect();
    names.dedup();
    format!("Left out of this update: {}", names.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: ProbeConfig = ProbeConfig {
        repo: true,
        aur: true,
        flatpak: true,
    };

    fn has(installed: &'static [&'static str]) -> impl Fn(&str) -> bool {
        move |p| installed.contains(&p)
    }

    #[test]
    fn leaving_a_source_out_switches_it_off_for_the_run() {
        let cfg = without(ALL, &[Source::Aur]);
        assert!(cfg.repo && !cfg.aur && cfg.flatpak);
        assert_eq!(without(ALL, &[]), ALL);
    }

    #[test]
    fn repo_and_aur_switch_together_under_topgrade() {
        let mut out = Vec::new();
        toggle(&mut out, Source::Aur, false, true);
        assert_eq!(out, [Source::Repo, Source::Aur]);
        toggle(&mut out, Source::Repo, true, true);
        assert!(out.is_empty());
        toggle(&mut out, Source::Aur, false, false);
        assert_eq!(out, [Source::Aur]);
        toggle(&mut out, Source::Aur, false, false);
        assert_eq!(out, [Source::Aur], "no duplicates");
    }

    #[test]
    fn native_steps_follow_the_sources_left_in() {
        let arch = has(&["paru", "pacman", "flatpak"]);
        assert_eq!(native_steps(ALL, &arch), ["paru -Syu", "flatpak update"]);
        assert_eq!(
            native_steps(without(ALL, &[Source::Repo, Source::Flatpak]), &arch),
            ["paru -Sua"]
        );
        assert_eq!(
            native_steps(without(ALL, &[Source::Aur]), &arch),
            ["sudo pacman -Syu", "flatpak update"]
        );
        // No helper: the AUR alone has nothing to run.
        let bare = has(&["pacman"]);
        assert!(native_steps(without(ALL, &[Source::Repo]), &bare).is_empty());
        assert_eq!(native_steps(ALL, has(&["apt"])), ["sudo apt upgrade"]);
    }

    #[test]
    fn topgrade_disables_each_left_out_step_once() {
        let tg = has(&["topgrade"]);
        assert_eq!(
            upgrade_steps(SystemUpdateBackend::Topgrade, ALL, &[], &tg).unwrap(),
            ["topgrade"]
        );
        assert_eq!(
            upgrade_steps(
                SystemUpdateBackend::Topgrade,
                ALL,
                &[Source::Repo, Source::Aur, Source::Flatpak],
                &tg
            )
            .unwrap(),
            ["topgrade --disable system --disable flatpak"]
        );
        assert!(
            upgrade_steps(SystemUpdateBackend::Topgrade, ALL, &[], has(&[]))
                .unwrap_err()
                .contains("package topgrade")
        );
    }

    #[test]
    fn the_copied_command_chains_the_steps() {
        let steps = vec!["paru -Syu".to_string(), "flatpak update".to_string()];
        assert_eq!(command_line(&steps), "paru -Syu && flatpak update");
        assert_eq!(left_out_note(&[]), "");
        assert_eq!(
            left_out_note(&[Source::Flatpak, Source::Aur]),
            "Left out of this update: AUR, Flatpak"
        );
    }
}
