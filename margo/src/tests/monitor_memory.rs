//! A monitor that is unplugged and plugged in again, or switched off and
//! on, gets back its tags, its per-tag layouts and the windows that had to
//! move away from it (`state/monitor_memory.rs`).

use margo_layouts::LayoutId;

use super::fixture::Fixture;
use crate::state::monitor_memory::REMEMBERED_MONITORS;

fn map_window(fx: &mut Fixture) -> usize {
    let id = fx.add_client();
    let (_toplevel, surface) = fx.client(id).create_toplevel();
    surface.commit();
    fx.client(id).flush();
    fx.roundtrip(id);
    fx.server.state.clients.len() - 1
}

/// Two outputs, two windows on DP-2: one on tag 3, one on tag 4. DP-2 shows
/// tag 3 in the scroller layout.
fn docked() -> Fixture {
    let mut fx = Fixture::new();
    fx.add_output("eDP-1", (1920, 1080));
    fx.add_output("DP-2", (2560, 1440));
    for tags in [1 << 2, 1 << 3] {
        let i = map_window(&mut fx);
        let c = &mut fx.server.state.clients[i];
        c.monitor = 1;
        c.tags = tags;
    }
    fx.server.state.view_tag_on(1, 1 << 2);
    let m = &mut fx.server.state.monitors[1];
    m.pertag.ltidxs[3] = LayoutId::Scroller;
    m.pertag.mfacts[3] = 0.7;
    fx.server.state.arrange_all();
    fx
}

fn unplug(fx: &mut Fixture, name: &str) {
    let state = &mut fx.server.state;
    let output = state
        .monitors
        .iter()
        .find(|m| m.name == name)
        .expect("plugged")
        .output
        .clone();
    state.mirror_output_unplugged(name);
    state.migrate_clients_off_output(&output);
    state.remove_output(&output);
}

fn plug(fx: &mut Fixture, name: &str) -> usize {
    fx.add_output(name, (2560, 1440));
    let idx = fx.server.state.monitors.len() - 1;
    fx.server.state.restore_plugged_monitor(idx);
    idx
}

fn tags_and_monitors(fx: &Fixture) -> Vec<(String, u32)> {
    let s = &fx.server.state;
    s.clients
        .iter()
        .map(|c| (s.monitors[c.monitor].name.clone(), c.tags))
        .collect()
}

#[test]
fn a_replugged_monitor_gets_its_tags_layouts_and_windows_back() {
    let mut fx = docked();

    unplug(&mut fx, "DP-2");
    assert_eq!(fx.server.state.monitors.len(), 1);
    assert!(
        tags_and_monitors(&fx).iter().all(|(m, _)| m == "eDP-1"),
        "the windows moved to the laptop panel"
    );

    let idx = plug(&mut fx, "DP-2");
    let m = &fx.server.state.monitors[idx];
    assert_eq!(m.current_tagset(), 1 << 2, "it shows tag 3 again");
    assert_eq!(m.pertag.ltidxs[3], LayoutId::Scroller);
    assert!((m.pertag.mfacts[3] - 0.7).abs() < f32::EPSILON);
    assert_eq!(
        tags_and_monitors(&fx),
        vec![("DP-2".to_string(), 1 << 2), ("DP-2".to_string(), 1 << 3)],
        "each window is back on DP-2 with its own tag"
    );
    assert!(
        fx.server.state.monitor_memory.is_empty(),
        "nothing is left to restore"
    );
}

#[test]
fn a_window_sent_elsewhere_after_the_unplug_stays_there() {
    let mut fx = docked();
    fx.add_output("DP-3", (1920, 1080));
    unplug(&mut fx, "DP-2");
    // The user puts the first window on DP-3 meanwhile.
    let dp3 = fx
        .server
        .state
        .monitors
        .iter()
        .position(|m| m.name == "DP-3")
        .unwrap();
    fx.server.state.clients[0].monitor = dp3;

    plug(&mut fx, "DP-2");
    let placed = tags_and_monitors(&fx);
    assert_eq!(placed[0].0, "DP-3", "a window the user moved is left alone");
    assert_eq!(placed[1], ("DP-2".to_string(), 1 << 3));
}

#[test]
fn a_monitor_switched_off_stays_off_when_plugged_in_again() {
    let mut fx = docked();
    assert!(fx.server.state.disable_monitor(1));
    unplug(&mut fx, "DP-2");

    let idx = plug(&mut fx, "DP-2");
    assert!(!fx.server.state.monitors[idx].enabled, "still switched off");
    assert!(
        tags_and_monitors(&fx).iter().all(|(m, _)| m == "eDP-1"),
        "its windows wait on the panel"
    );

    // Switched on, it gets its windows back.
    fx.server.state.enable_monitor(idx);
    assert_eq!(
        tags_and_monitors(&fx),
        vec![("DP-2".to_string(), 1 << 2), ("DP-2".to_string(), 1 << 3)],
    );
}

#[test]
fn switching_a_monitor_off_and_on_brings_its_windows_back() {
    let mut fx = docked();
    assert!(fx.server.state.disable_monitor(1));
    assert!(
        tags_and_monitors(&fx).iter().all(|(m, _)| m == "eDP-1"),
        "moved while it is off"
    );
    fx.server.state.enable_monitor(1);
    assert_eq!(
        tags_and_monitors(&fx),
        vec![("DP-2".to_string(), 1 << 2), ("DP-2".to_string(), 1 << 3)],
    );
}

#[test]
fn windows_leave_for_an_enabled_monitor_not_a_switched_off_one() {
    let mut fx = Fixture::new();
    fx.add_output("eDP-1", (1920, 1080));
    fx.add_output("DP-2", (2560, 1440));
    fx.add_output("DP-3", (1920, 1080));
    let i = map_window(&mut fx);
    fx.server.state.clients[i].monitor = 2;
    // eDP-1 is off (lid closed); DP-3 is pulled.
    assert!(fx.server.state.disable_monitor(0));
    unplug(&mut fx, "DP-3");
    assert_eq!(tags_and_monitors(&fx)[0].0, "DP-2");
}

#[test]
fn a_new_monitor_on_the_port_keeps_the_defaults() {
    let mut fx = docked();
    unplug(&mut fx, "DP-2");
    // Another port: nothing remembered for it.
    let idx = plug(&mut fx, "HDMI-A-1");
    assert_eq!(fx.server.state.monitors[idx].current_tagset(), 1);
    assert_eq!(
        fx.server.state.monitors[idx].pertag.ltidxs[3],
        LayoutId::Tile
    );
    assert_eq!(
        fx.server.state.monitor_memory.len(),
        1,
        "DP-2 is still remembered"
    );
}

#[test]
fn only_the_last_monitors_are_remembered() {
    let mut fx = Fixture::new();
    fx.add_output("eDP-1", (1920, 1080));
    for n in 0..REMEMBERED_MONITORS + 2 {
        let name = format!("DP-{n}");
        fx.add_output(&name, (1920, 1080));
        unplug(&mut fx, &name);
    }
    assert_eq!(fx.server.state.monitor_memory.len(), REMEMBERED_MONITORS);
    let key = |n: usize| crate::state::monitor_memory::OutputKey {
        name: format!("DP-{n}"),
        make: "test".into(),
        model: "test".into(),
        serial: format!("DP-{n}"),
    };
    assert!(
        fx.server.state.monitor_memory.get(&key(0)).is_none(),
        "oldest forgotten"
    );
    assert!(
        fx.server
            .state
            .monitor_memory
            .get(&key(REMEMBERED_MONITORS + 1))
            .is_some()
    );
}
