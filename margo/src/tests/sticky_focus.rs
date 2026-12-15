//! Tag switches with a sticky window: the sticky window (`sticky_window`,
//! visible on every tag) must not take focus on each switch just because it
//! was focused last — the tag's own windows come first, and the sticky
//! window is focused only on a tag that has nothing else.

use super::fixture::Fixture;

const TAG1: u32 = 1;
const TAG2: u32 = 1 << 1;
const TAG3: u32 = 1 << 2;

fn spawn(fx: &mut Fixture) -> usize {
    let id = fx.add_client();
    let (_toplevel, surface) = fx.client(id).create_toplevel();
    surface.commit();
    fx.client(id).flush();
    fx.roundtrip(id);
    fx.server
        .state
        .focused_client_idx()
        .expect("the new window is focused")
}

fn focused(fx: &Fixture) -> Option<usize> {
    fx.server.state.focused_client_idx()
}

#[test]
fn a_tag_switch_focuses_the_tags_own_window_not_the_sticky_one() {
    let mut fx = Fixture::new();
    fx.add_keyboard();
    fx.add_output("DP-1", (1920, 1080));

    // Window A on tag 2, then back on tag 1: window B, made sticky.
    let a = spawn(&mut fx);
    fx.server.state.tag_focused(TAG2);
    let b = spawn(&mut fx);
    assert_ne!(a, b);
    fx.server.state.toggle_sticky();
    assert!(fx.server.state.clients[b].is_global);
    assert_eq!(focused(&fx), Some(b), "the sticky window was focused last");

    // Tag 2 shows A and the sticky B; A must get focus.
    fx.server.state.view_tag(TAG2);
    assert_eq!(focused(&fx), Some(a));

    // Focus the sticky window there, switch away and back: still A.
    let bw = fx.server.state.clients[b].window.clone();
    fx.server
        .state
        .focus_surface(Some(crate::state::FocusTarget::Window(bw)));
    assert_eq!(focused(&fx), Some(b));
    fx.server.state.view_tag(TAG1);
    fx.server.state.view_tag(TAG2);
    assert_eq!(focused(&fx), Some(a));

    // A tag with only the sticky window focuses it.
    fx.server.state.view_tag(TAG3);
    assert_eq!(focused(&fx), Some(b));
}
