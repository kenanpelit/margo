//! Overview jump mode (`togglejump`, mango a515ad9b / e5786bf2).

use super::fixture::Fixture;

fn windows(fx: &mut Fixture, n: usize) {
    fx.add_keyboard();
    fx.add_output("DP-1", (1920, 1080));
    fx.server.state.config.animations = false;
    for _ in 0..n {
        let id = fx.add_client();
        let (_toplevel, surface) = fx.client(id).create_toplevel();
        surface.commit();
        fx.client(id).flush();
        fx.roundtrip(id);
    }
}

fn toggle(fx: &mut Fixture, arg: &str) {
    let arg = margo_config::Arg {
        v: (!arg.is_empty()).then(|| arg.to_string()),
        ..Default::default()
    };
    crate::dispatch::dispatch_action(&mut fx.server.state, "togglejump", &arg);
}

#[test]
fn a_hint_focuses_its_window_and_closes_the_overview() {
    let mut fx = Fixture::new();
    windows(&mut fx, 3);
    toggle(&mut fx, "");
    let state = &mut fx.server.state;
    assert!(state.is_overview_open());
    let hints = state.jump.as_ref().expect("jump mode").hints.clone();
    assert_eq!(hints.len(), 3);
    let labels: String = hints.iter().map(|(_, l)| *l).collect();
    assert_eq!(labels, "HJK", "labels in jump_labels order");

    let (target, _) = hints[1];
    assert!(state.jump_key(u32::from('j')), "lower case matches");
    assert!(!state.is_overview_open());
    assert!(state.jump.is_none());
    let focused = state.focused_client_idx().unwrap();
    assert_eq!(state.clients[focused].id, target);
}

#[test]
fn escape_leaves_and_other_characters_are_swallowed() {
    let mut fx = Fixture::new();
    windows(&mut fx, 2);
    toggle(&mut fx, "");
    let state = &mut fx.server.state;
    assert!(
        state.jump_key(u32::from('z')),
        "an unused character is taken, not typed"
    );
    assert!(state.is_overview_open(), "and does nothing else");
    assert!(
        !state.jump_key(0xffbe),
        "F1 is not a character: binds still get it"
    );
    assert!(state.jump_key(0xff1b), "Escape");
    assert!(!state.is_overview_open() && state.jump.is_none());
    assert!(!state.jump_key(u32::from('h')), "no jump mode, no capture");
}

#[test]
fn togglejump_closes_an_open_overview_and_1_limits_hints_to_the_current_tags() {
    let mut fx = Fixture::new();
    windows(&mut fx, 3);
    let home = fx.server.state.monitors[0].current_tagset();
    fx.server.state.clients[2].tags = home << 1;
    toggle(&mut fx, "1");
    let hinted: Vec<u64> = fx
        .server
        .state
        .jump
        .as_ref()
        .unwrap()
        .hints
        .iter()
        .map(|(id, _)| *id)
        .collect();
    assert_eq!(hinted.len(), 2, "the window on another tag gets no hint");
    assert!(!hinted.contains(&fx.server.state.clients[2].id));
    toggle(&mut fx, "");
    assert!(
        !fx.server.state.is_overview_open(),
        "a second togglejump closes it"
    );

    // Closing the overview any other way ends jump mode too.
    toggle(&mut fx, "");
    fx.server.state.toggle_overview();
    assert!(fx.server.state.jump.is_none());
}
