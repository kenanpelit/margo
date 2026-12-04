//! Lid / tablet-mode switches → `switchbind`.

use smithay::backend::input::InputBackend;

use crate::state::MargoState;

/// `switchbind = lid_on|lid_off|tablet_on|…,action,…` (mango): a switch
/// turning on or off runs the first bind for that switch and state — a
/// lid bind never runs when a convertible enters tablet mode.
pub(super) fn handle_switch_toggle<
    B: InputBackend,
    E: smithay::backend::input::SwitchToggleEvent<B>,
>(
    state: &mut MargoState,
    event: E,
) {
    use smithay::backend::input::Switch;
    use smithay::backend::input::SwitchState;
    let fold = match event.state() {
        SwitchState::On => margo_config::FoldState::Fold,
        SwitchState::Off => margo_config::FoldState::Unfold,
    };
    let switch = match event.switch() {
        Some(Switch::Lid) => margo_config::SwitchKind::Lid,
        Some(Switch::TabletMode) => margo_config::SwitchKind::TabletMode,
        // libinput reports no other switch kinds today.
        _ => return,
    };
    let Some(bind) = state
        .config
        .switch_bindings
        .iter()
        .find(|b| b.fold == fold && b.switch == switch)
        .cloned()
    else {
        return;
    };
    tracing::info!(switch = ?event.switch(), ?fold, action = %bind.action, "switchbind");
    crate::dispatch::dispatch_action(state, &bind.action, &bind.arg);
    state.request_repaint();
}
