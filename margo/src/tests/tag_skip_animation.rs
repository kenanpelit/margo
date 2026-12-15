//! `no_animation` tag switches (port of niri `17111dbd`, "actions: add
//! option to disable animation when switching workspaces").
//!
//! A tag-switch action (`view`, `tagall`, `viewtoleft`/`viewtoright` and
//! their `_have_client` aliases, `view_insert`, `tagview`) carrying the
//! flag (`Arg::skip_animation`, from `view,2,no_animation` in a bind or
//! `mctl dispatch view 2 no_animation`) must switch instantly: no
//! outgoing slide snapshot, no incoming off-screen staging, any tag slide
//! already in flight on that monitor snapped to its end. Unflagged
//! switches keep animating exactly as before.

use super::fixture::Fixture;
use crate::dispatch::dispatch_action;
use crate::render::open_close::OpenCloseKind;
use margo_config::Arg;

const TAG1: u32 = 1;
const TAG2: u32 = 1 << 1;

/// One output; window 0 on tag 1, window 1 moved to tag 2 (after being
/// arranged on tag 1, so it has a real slot size the next visit can
/// slide). Tag 1 is in view and no snapshot is pending.
fn two_tags() -> Fixture {
    let mut fx = Fixture::new();
    fx.add_keyboard();
    fx.add_output("DP-1", (1920, 1080));
    for _ in 0..2 {
        let id = fx.add_client();
        let (_toplevel, surface) = fx.client(id).create_toplevel();
        surface.commit();
        fx.client(id).flush();
        fx.roundtrip(id);
    }
    let state = &mut fx.server.state;
    let moved = state.focused_client_idx().expect("a focused window");
    state.tag_focused(TAG2);
    assert_eq!(state.clients[moved].tags, TAG2);
    assert_eq!(state.monitors[0].current_tagset(), TAG1);
    state.closing_clients.clear();
    // `tag_focused` leaves its snap guard on the now-hidden window; a
    // window that simply lives on tag 2 doesn't carry one.
    for c in &mut state.clients {
        c.animation.running = false;
        c.is_tag_switching = false;
    }
    fx
}

fn on_tag(fx: &Fixture, tag: u32) -> usize {
    fx.server
        .state
        .clients
        .iter()
        .position(|c| c.tags == tag)
        .expect("a window on the tag")
}

fn tag_slides(fx: &Fixture) -> usize {
    fx.server
        .state
        .closing_clients
        .iter()
        .filter(|cc| cc.tags == !0u32 && matches!(cc.kind, OpenCloseKind::Slide(_)))
        .count()
}

fn view(mask: u32, skip_animation: bool) -> Arg {
    Arg {
        i: mask as i32,
        ui: mask,
        skip_animation,
        ..Default::default()
    }
}

fn flag() -> Arg {
    Arg {
        skip_animation: true,
        ..Default::default()
    }
}

fn assert_settled_on_screen(fx: &Fixture, idx: usize) {
    let c = &fx.server.state.clients[idx];
    assert!(!c.animation.running, "window must not be animating");
    assert!(!c.is_tag_switching, "snap guard must not linger");
    assert!(
        (0..1920).contains(&c.geom.x) && (0..1080).contains(&c.geom.y),
        "window must sit in its on-screen slot, got {:?}",
        c.geom
    );
}

#[test]
fn plain_view_still_slides() {
    let mut fx = two_tags();
    let incoming = on_tag(&fx, TAG2);
    let _ = dispatch_action(&mut fx.server.state, "view", &view(TAG2, false));

    assert_eq!(fx.server.state.monitors[0].current_tagset(), TAG2);
    assert_eq!(tag_slides(&fx), 1, "the outgoing window slides off");
    assert!(
        fx.server.state.clients[incoming].animation.running,
        "the incoming window slides in"
    );
}

#[test]
fn flagged_view_switches_instantly() {
    let mut fx = two_tags();
    let incoming = on_tag(&fx, TAG2);
    let _ = dispatch_action(&mut fx.server.state, "view", &view(TAG2, true));

    assert_eq!(fx.server.state.monitors[0].current_tagset(), TAG2);
    assert_eq!(tag_slides(&fx), 0, "no outgoing slide snapshot");
    assert!(fx.server.state.closing_clients.is_empty());
    assert_settled_on_screen(&fx, incoming);
    assert!(!fx.server.state.tag_skip_animation, "latch must reset");
}

#[test]
fn flagged_view_cancels_a_slide_in_flight() {
    let mut fx = two_tags();
    let home = on_tag(&fx, TAG1);
    // Animated 1 → 2, then instantly back while that slide still runs.
    let _ = dispatch_action(&mut fx.server.state, "view", &view(TAG2, false));
    assert_eq!(tag_slides(&fx), 1);
    let _ = dispatch_action(&mut fx.server.state, "view", &view(TAG1, true));

    assert_eq!(fx.server.state.monitors[0].current_tagset(), TAG1);
    assert_eq!(tag_slides(&fx), 0, "in-flight slide snapshot dropped");
    assert_settled_on_screen(&fx, home);
}

#[test]
fn flagged_relative_switches_are_instant() {
    for (action, from, to) in [
        ("viewtoright", TAG1, TAG2),
        ("viewtoright_have_client", TAG1, TAG2),
        ("viewtoleft", TAG2, TAG1),
        ("viewtoleft_have_client", TAG2, TAG1),
    ] {
        let mut fx = two_tags();
        if from != TAG1 {
            let _ = dispatch_action(&mut fx.server.state, "view", &view(from, true));
        }
        let _ = dispatch_action(&mut fx.server.state, action, &flag());
        assert_eq!(fx.server.state.monitors[0].current_tagset(), to, "{action}");
        assert_eq!(tag_slides(&fx), 0, "{action}: no slide");
        assert_settled_on_screen(&fx, on_tag(&fx, to));
        assert!(!fx.server.state.tag_skip_animation, "{action}: latch");
    }
}

#[test]
fn flagged_tagview_skips_slide_and_departure_fade() {
    let mut fx = two_tags();
    let moved = fx.server.state.focused_client_idx().expect("focused");
    let arg = view(TAG2, true);
    let _ = dispatch_action(&mut fx.server.state, "tagview", &arg);

    assert_eq!(fx.server.state.clients[moved].tags, TAG2);
    assert_eq!(fx.server.state.monitors[0].current_tagset(), TAG2);
    assert!(
        fx.server.state.closing_clients.is_empty(),
        "neither the tag slide nor the departure fade may run"
    );
    assert_settled_on_screen(&fx, moved);
}

#[test]
fn flagged_tagall_is_instant() {
    let mut fx = two_tags();
    let _ = dispatch_action(&mut fx.server.state, "tagall", &flag());
    assert_eq!(fx.server.state.monitors[0].current_tagset(), crate::TAGMASK);
    assert!(fx.server.state.closing_clients.is_empty());
    for idx in 0..fx.server.state.clients.len() {
        assert_settled_on_screen(&fx, idx);
    }
}

#[test]
fn latch_resets_when_the_switch_is_a_no_op() {
    let mut fx = two_tags();
    // Viewing the current tag with no previous tag to toggle back to
    // returns before `view_tag_on` reads the latch.
    fx.server.state.monitors[0].tagset = [TAG1, TAG1];
    let _ = dispatch_action(&mut fx.server.state, "view", &view(TAG1, true));
    assert!(!fx.server.state.tag_skip_animation);
    // …so the next, unflagged switch animates normally.
    let _ = dispatch_action(&mut fx.server.state, "view", &view(TAG2, false));
    assert_eq!(tag_slides(&fx), 1);
}

#[test]
fn ipc_dispatch_flag_reaches_the_switch() {
    let mut fx = two_tags();
    let args: Vec<String> = ["2", "no_animation"].map(String::from).to_vec();
    let arg = crate::ipc::server::args_to_dispatch_arg("view", &args);
    let _ = dispatch_action(&mut fx.server.state, "view", &arg);
    assert_eq!(fx.server.state.monitors[0].current_tagset(), TAG2);
    assert_eq!(tag_slides(&fx), 0);
}
