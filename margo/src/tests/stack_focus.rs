//! `focusstack, stack_next` / `stack_prev` (mango cec51465): cycle focus
//! through the stack only, leaving the master area out.

use super::fixture::Fixture;
use crate::layout::LayoutId;
use crate::state::FocusTarget;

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

fn set_layout(fx: &mut Fixture, layout: LayoutId, nmaster: u32) {
    let mon = &mut fx.server.state.monitors[0];
    let curtag = mon.pertag.curtag;
    mon.pertag.ltidxs[curtag] = layout;
    mon.pertag.nmasters[curtag] = nmaster;
    fx.server.state.arrange_monitor(0);
}

fn focus(fx: &mut Fixture, idx: usize) {
    let w = fx.server.state.clients[idx].window.clone();
    fx.server.state.focus_surface(Some(FocusTarget::Window(w)));
}

fn step(fx: &mut Fixture, arg: &str) -> usize {
    let arg = margo_config::Arg {
        v: Some(arg.to_string()),
        ..Default::default()
    };
    crate::dispatch::dispatch_action(&mut fx.server.state, "focusstack", &arg);
    fx.server
        .state
        .focused_client_idx()
        .expect("a focused window")
}

#[test]
fn stack_next_and_prev_skip_the_master_area() {
    let mut fx = Fixture::new();
    windows(&mut fx, 4);
    set_layout(&mut fx, LayoutId::Tile, 1);
    focus(&mut fx, 1);
    assert_eq!(step(&mut fx, "stack_next"), 2);
    assert_eq!(step(&mut fx, "stack_next"), 3);
    assert_eq!(step(&mut fx, "stack_next"), 1, "wraps past the master");
    assert_eq!(step(&mut fx, "stack_prev"), 3);

    // Plain next still visits the master.
    focus(&mut fx, 3);
    assert_eq!(step(&mut fx, "next"), 0);

    // From the master, stack_next enters the stack.
    assert_eq!(step(&mut fx, "stack_next"), 1);

    set_layout(&mut fx, LayoutId::Tile, 2);
    focus(&mut fx, 2);
    assert_eq!(step(&mut fx, "stack_next"), 3);
    assert_eq!(step(&mut fx, "stack_next"), 2, "both masters are skipped");
}

#[test]
fn stack_next_is_plain_next_without_a_master_area() {
    let mut fx = Fixture::new();
    windows(&mut fx, 3);
    set_layout(&mut fx, LayoutId::Grid, 1);
    focus(&mut fx, 2);
    assert_eq!(step(&mut fx, "stack_next"), 0, "grid has no master to skip");
}
