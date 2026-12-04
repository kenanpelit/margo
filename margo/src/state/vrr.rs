//! Variable refresh rate (FreeSync / Adaptive-Sync) per output.
//!
//! `monitorrule = …, vrr:1` keeps VRR on; `vrr:on-demand` turns it on only
//! while a window with a `vrr` window rule is shown on that output — or,
//! with `vrr:fullscreen`, only while it is fullscreen (niri 83193223: a
//! game in fullscreen gets VRR, the desktop doesn't flicker). The udev
//! backend asks [`MargoState::output_wants_vrr`] before every frame and
//! flips the connector's `VRR_ENABLED` when the answer changes.

use margo_config::{MonitorRule, WindowVrr};

use super::MargoState;

/// What the config asks of one output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum VrrMode {
    Off,
    Always,
    OnDemand,
}

/// The output's VRR mode from the first monitor rule for it (the rule the
/// output was set up with: name, else a rule naming no output).
pub(crate) fn vrr_mode(rules: &[MonitorRule], output_name: &str) -> VrrMode {
    let rule = rules
        .iter()
        .find(|r| r.name.as_deref().is_none_or(|n| n == output_name));
    match rule {
        Some(r) if r.vrr => VrrMode::Always,
        Some(r) if r.vrr_on_demand => VrrMode::OnDemand,
        _ => VrrMode::Off,
    }
}

/// Whether a window with rule `vrr` asks for VRR now.
pub(crate) fn window_wants_vrr(vrr: Option<WindowVrr>, fullscreen: bool) -> bool {
    match vrr {
        Some(WindowVrr::On) => true,
        Some(WindowVrr::FullscreenOnly) => fullscreen,
        Some(WindowVrr::Off) | None => false,
    }
}

impl MargoState {
    /// Whether output `name` should run with VRR on for the next frame.
    /// An output-management client's choice (`wlr-randr --adaptive-sync`)
    /// overrides the config until the next reload.
    pub(crate) fn output_wants_vrr(&self, name: &str) -> bool {
        let Some(mon_idx) = self.monitors.iter().position(|m| m.name == name) else {
            return false;
        };
        let mon = &self.monitors[mon_idx];
        if let Some(on) = mon.vrr_override {
            return on;
        }
        match vrr_mode(&self.config.monitor_rules, name) {
            VrrMode::Off => false,
            VrrMode::Always => true,
            VrrMode::OnDemand => {
                let tagset = mon.current_tagset();
                self.clients.iter().any(|c| {
                    c.monitor == mon_idx
                        && c.is_visible_on(mon_idx, tagset)
                        && window_wants_vrr(c.vrr, c.is_fullscreen)
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(name: Option<&str>, vrr: bool, on_demand: bool) -> MonitorRule {
        MonitorRule {
            name: name.map(str::to_string),
            vrr,
            vrr_on_demand: on_demand,
            ..Default::default()
        }
    }

    #[test]
    fn the_first_matching_rule_sets_the_mode() {
        let rules = [rule(Some("DP-1"), true, false), rule(None, false, true)];
        assert_eq!(vrr_mode(&rules, "DP-1"), VrrMode::Always);
        assert_eq!(vrr_mode(&rules, "eDP-1"), VrrMode::OnDemand);
        assert_eq!(vrr_mode(&[], "eDP-1"), VrrMode::Off);
    }

    #[test]
    fn a_fullscreen_only_window_wants_vrr_only_in_fullscreen() {
        assert!(window_wants_vrr(Some(WindowVrr::On), false));
        assert!(!window_wants_vrr(Some(WindowVrr::FullscreenOnly), false));
        assert!(window_wants_vrr(Some(WindowVrr::FullscreenOnly), true));
        assert!(!window_wants_vrr(Some(WindowVrr::Off), true));
        assert!(!window_wants_vrr(None, true));
    }

    #[test]
    fn the_parser_reads_on_demand_and_window_rules() {
        let cfg = margo_config::parse_config_str(
            "monitorrule = name:DP-1, vrr:on-demand\nmonitorrule = name:DP-2, adaptive_sync:1\n\
             windowrule = vrr:fullscreen, appid:^steam_app_\nwindowrule = vrr:1, appid:^mpv$\n",
            None,
        )
        .unwrap();
        assert_eq!(vrr_mode(&cfg.monitor_rules, "DP-1"), VrrMode::OnDemand);
        assert_eq!(vrr_mode(&cfg.monitor_rules, "DP-2"), VrrMode::Always);
        assert_eq!(cfg.window_rules[0].vrr, Some(WindowVrr::FullscreenOnly));
        assert_eq!(cfg.window_rules[1].vrr, Some(WindowVrr::On));
    }
}
