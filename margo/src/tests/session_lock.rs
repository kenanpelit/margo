//! Integration tests for `SessionLockHandler` (W4.2 Phase 1
//! extracted impl at `state/handlers/session_lock.rs`).
//!
//! `ext-session-lock-v1` is what swaylock / gtklock / noctalia's
//! lock-screen bind. The handler:
//!
//! * `lock(confirmation)` flips `state.session_locked = true`,
//!   confirms the lock to the client, and re-arranges all monitors.
//! * `new_surface(...)` MUST configure with a non-zero size before
//!   the client will attach a buffer — without this, the lock
//!   surface stays unmapped and you get the "alt+l → black screen"
//!   symptom. Tests assert that lock_surfaces grows and that
//!   subsequent locks are tracked.
//! * `unlock()` flips back to false (covered indirectly via
//!   destroy → SessionLocker drop).

use super::fixture::Fixture;

#[test]
fn lock_request_flips_session_locked() {
    let mut fx = Fixture::new();
    let id = fx.add_client();
    assert!(
        !fx.server.state.session_locked,
        "fresh fixture starts unlocked",
    );

    let _lock = fx.client(id).create_session_lock();
    fx.roundtrip(id);

    assert!(
        fx.server.state.session_locked,
        "ext_session_lock.lock() must flip state.session_locked",
    );
}

#[test]
fn a_dead_lock_surface_is_pruned_instead_of_kept_forever() {
    // Reproduces the crash a real incident traced back here: a locking
    // client (mlock) gets SIGKILLed while genuinely locked (e.g. because
    // something ran it with an unexpected flag and then force-killed it
    // after a timeout). Per ext-session-lock-v1's own design, margo is
    // *supposed* to stay locked when that happens -- but it must not keep
    // rendering/touching the now-dead LockSurface forever, which is what
    // crashed the compositor.
    let mut fx = Fixture::new();
    fx.add_output("DP-1", (1920, 1080));
    let id = fx.add_client();

    let lock = fx.client(id).create_session_lock();
    let (_compositor, surface) = fx.client(id).create_surface();
    let output = fx.client(id).bind_output();
    let _lock_surface = fx.client(id).create_lock_surface(&lock, &surface, &output);
    fx.roundtrip(id);

    assert!(fx.server.state.session_locked, "lock() must flip the flag");
    assert_eq!(
        fx.server.state.lock_surfaces.len(),
        1,
        "new_surface() must have recorded the lock surface"
    );

    // The client dies WITHOUT unlock_and_destroy -- exactly what
    // spawn_help's 2-second timeout did to mlock in the real incident.
    fx.kill_client(id);

    assert!(
        fx.server.state.session_locked,
        "staying locked after the locker dies is the correct, deliberate \
         security behavior -- do not regress this into an auto-unlock"
    );

    // The bug: without pruning, the dead LockSurface sits in
    // `lock_surfaces` forever, and every subsequent frame's
    // `send_frame_callbacks` (and the udev render path) touches its
    // now-destroyed wl_surface.
    fx.server.state.send_frame_callbacks(
        &fx.server.state.monitors[0].output.clone(),
        std::time::Duration::ZERO,
    );

    assert!(
        fx.server.state.lock_surfaces.is_empty(),
        "a dead LockSurface must be pruned once its client disconnects, \
         not kept around to be touched by later frames"
    );
}

#[test]
fn destroy_lock_object_unlocks() {
    // Per protocol: dropping the lock proxy without `unlock_and_destroy`
    // is an error, but the lock proxy's destroy invokes unlock first.
    // Margo's handler should observe the cleanup and clear
    // session_locked.
    let mut fx = Fixture::new();
    let id = fx.add_client();

    let lock = fx.client(id).create_session_lock();
    fx.roundtrip(id);
    assert!(fx.server.state.session_locked);

    lock.unlock_and_destroy();
    fx.client(id).flush();
    fx.roundtrip(id);

    assert!(
        !fx.server.state.session_locked,
        "unlock_and_destroy must flip session_locked back to false",
    );
}

#[test]
fn lock_state_is_published_to_ipc_watchers() {
    // mshell decides "is the screen locked?" (lock-before-sleep, the lock
    // button, the lock-screen sidecar) from this field instead of scanning
    // /proc for a process named mlock, so every edge must reach `watch state`.
    let mut fx = Fixture::new();
    let id = fx.add_client();
    assert_eq!(
        fx.server.state.build_state_snapshot()["session_locked"],
        serde_json::json!(false)
    );

    let lock = fx.client(id).create_session_lock();
    fx.server.state.state_dirty.set(false);
    fx.roundtrip(id);
    assert!(
        fx.server.state.state_dirty.get(),
        "lock() must push a watch frame"
    );
    assert_eq!(
        fx.server.state.build_state_snapshot()["session_locked"],
        serde_json::json!(true)
    );

    fx.server.state.state_dirty.set(false);
    lock.unlock_and_destroy();
    fx.client(id).flush();
    fx.roundtrip(id);
    assert!(
        fx.server.state.state_dirty.get(),
        "unlock() must push a watch frame"
    );
    assert_eq!(
        fx.server.state.build_state_snapshot()["session_locked"],
        serde_json::json!(false)
    );
}

/// Lock the session with a live client holding one mapped lock surface on
/// `DP-1`; returns the fixture, the locker's id, and the protocol objects the
/// caller must keep alive.
fn locked_by_live_client() -> (
    Fixture,
    super::client::ClientId,
    impl Sized, // keeps the lock + surface proxies alive
) {
    let mut fx = Fixture::new();
    fx.add_output("DP-1", (1920, 1080));
    let id = fx.add_client();
    let lock = fx.client(id).create_session_lock();
    let (_compositor, surface) = fx.client(id).create_surface();
    let output = fx.client(id).bind_output();
    let lock_surface = fx.client(id).create_lock_surface(&lock, &surface, &output);
    fx.roundtrip(id);
    assert!(fx.server.state.session_locked);
    (fx, id, (lock, surface, lock_surface, _compositor, output))
}

#[test]
fn force_unlock_is_refused_while_a_live_locker_holds_the_lock() {
    // `force_unlock` is reachable from a keybind (shipped in the default
    // binds for a long time) and from `mctl dispatch`. While the locker is
    // alive and showing its surface, honouring it would unlock the screen
    // without a password.
    let (mut fx, _id, _keep) = locked_by_live_client();

    fx.server.state.force_unlock();

    assert!(
        fx.server.state.session_locked,
        "force_unlock must not tear down a lock held by a live locker"
    );
    assert_eq!(fx.server.state.lock_surfaces.len(), 1);
}

#[test]
fn force_unlock_is_refused_through_dispatch_too() {
    let (mut fx, _id, _keep) = locked_by_live_client();

    let _ =
        crate::dispatch::dispatch_action(&mut fx.server.state, "force_unlock", &Default::default());

    assert!(fx.server.state.session_locked);
}

/// Lock with a live locker, then kill it: the state `force_unlock` and the
/// locker watchdog act on.
fn locked_with_a_dead_locker() -> Fixture {
    let (mut fx, id, keep) = locked_by_live_client();
    drop(keep);
    fx.kill_client(id);
    assert!(
        fx.server.state.session_locked,
        "a dead locker keeps the lock"
    );
    fx
}

fn spawns() -> u32 {
    crate::state::lock_guard::test_spawn_count()
}

#[test]
fn force_unlock_with_a_dead_locker_restarts_it_and_keeps_the_session_locked() {
    // force_unlock used to tear the lock down here without any password:
    // anyone at the keyboard could open the session after mlock was
    // OOM-killed. It now only restarts the locker.
    let mut fx = locked_with_a_dead_locker();
    let before = spawns();

    fx.server.state.force_unlock();

    assert!(fx.server.state.session_locked, "never unlocks without auth");
    assert_eq!(spawns(), before + 1, "the locker is started again");
    let _ =
        crate::dispatch::dispatch_action(&mut fx.server.state, "force_unlock", &Default::default());
    assert!(fx.server.state.session_locked);
    assert_eq!(
        spawns(),
        before + 1,
        "a second press inside the grace period waits"
    );
}

#[test]
fn a_dead_locker_is_restarted_automatically_with_a_bound() {
    use crate::state::lock_guard::{MAX_AUTO_RESPAWNS, RESPAWN_WINDOW, SPAWN_GRACE};
    let mut fx = locked_with_a_dead_locker();
    let before = spawns();
    let mut t = std::time::Instant::now();
    // Polled every loop iteration; each grace period another try.
    for _ in 0..(MAX_AUTO_RESPAWNS + 3) {
        fx.server.state.check_lock_owner(t);
        fx.server
            .state
            .check_lock_owner(t + std::time::Duration::from_millis(16));
        t += SPAWN_GRACE;
    }
    assert_eq!(spawns(), before + MAX_AUTO_RESPAWNS);
    assert!(
        fx.server.state.session_locked,
        "giving up keeps the session locked"
    );
    fx.server.state.check_lock_owner(t + RESPAWN_WINDOW);
    assert_eq!(
        spawns(),
        before + MAX_AUTO_RESPAWNS + 1,
        "retries after the window"
    );
    assert!(fx.server.state.session_locked);
}

#[test]
fn a_restarted_locker_takes_over_and_its_unlock_opens_the_session() {
    let mut fx = locked_with_a_dead_locker();
    fx.server.state.check_lock_owner(std::time::Instant::now());

    // What the respawned mlock does: lock, show a surface, authenticate.
    let id = fx.add_client();
    let lock = fx.client(id).create_session_lock();
    fx.roundtrip(id);
    assert!(fx.server.state.session_locked);
    assert!(
        fx.server.state.lock_owner_alive(),
        "the new locker owns the lock"
    );

    let before = spawns();
    fx.server.state.check_lock_owner(std::time::Instant::now());
    fx.server.state.force_unlock();
    assert_eq!(spawns(), before, "a live locker is never replaced");

    lock.unlock_and_destroy();
    fx.client(id).flush();
    fx.roundtrip(id);
    assert!(!fx.server.state.session_locked);
}

#[test]
fn force_unlock_and_the_watchdog_do_nothing_while_unlocked() {
    let mut fx = Fixture::new();
    fx.add_output("DP-1", (1920, 1080));
    let before = spawns();
    fx.server.state.force_unlock();
    fx.server.state.check_lock_owner(std::time::Instant::now());
    assert!(!fx.server.state.session_locked);
    assert_eq!(spawns(), before);
}

#[test]
fn force_unlock_with_a_live_locker_neither_unlocks_nor_spawns() {
    let (mut fx, _id, _keep) = locked_by_live_client();
    let before = spawns();
    fx.server.state.force_unlock();
    fx.server.state.check_lock_owner(std::time::Instant::now());
    assert!(fx.server.state.session_locked);
    assert_eq!(spawns(), before);
}

#[test]
fn logind_unlock_opens_a_lock_whose_locker_is_dead() {
    // `loginctl unlock-session` from a TTY / ssh: the authenticated escape
    // for a locker that can't be restarted.
    let mut fx = locked_with_a_dead_locker();
    fx.server.state.logind_unlock();
    assert!(!fx.server.state.session_locked);
    assert!(fx.server.state.lock_surfaces.is_empty());
}

#[test]
fn logind_unlock_also_ends_a_live_lock_and_tells_the_locker() {
    let (mut fx, id, _keep) = locked_by_live_client();
    fx.server.state.logind_unlock();
    assert!(!fx.server.state.session_locked);
    fx.roundtrip(id);
    assert!(
        fx.client(id).session_lock_finished(),
        "the locker gets `finished` so it exits instead of lingering"
    );
}

#[test]
fn force_unlock_is_refused_for_a_live_locker_without_a_surface() {
    // A live locker without a lock surface is not proof of a stuck lock:
    // unplugging every monitor drops all lock surfaces of a working lock.
    // Only a dead locker may be torn down, however long the lock has run.
    let mut fx = Fixture::new();
    fx.add_output("DP-1", (1920, 1080));
    let id = fx.add_client();
    let _lock = fx.client(id).create_session_lock();
    fx.roundtrip(id);
    assert!(fx.server.state.session_locked);

    fx.server.state.force_unlock();
    assert!(fx.server.state.session_locked);
}

#[test]
fn force_unlock_is_refused_after_every_output_is_unplugged() {
    // Locked for longer than the old 10 s no-surface grace, then the only monitor is unplugged (desktop DP
    // cable, docked laptop with the lid shut): the lock surfaces go with
    // the output. The force_unlock bind must still not open the session.
    let (mut fx, _id, _keep) = locked_by_live_client();
    let output = fx.server.state.monitors[0].output.clone();
    fx.server.state.remove_output(&output);
    assert!(fx.server.state.lock_surfaces.is_empty());

    fx.server.state.force_unlock();

    assert!(
        fx.server.state.session_locked,
        "a live locker keeps the lock with no output plugged in"
    );
}

#[test]
fn a_second_client_cannot_take_over_a_live_lock() {
    // Before the fix margo confirmed every lock request, which made the
    // newest lock object the owner. Any client could then lock and
    // immediately unlock_and_destroy, unlocking the session that mlock held.
    let (mut fx, locker, _keep) = locked_by_live_client();
    let intruder = fx.add_client();

    let lock = fx.client(intruder).create_session_lock();
    fx.roundtrip(intruder);
    lock.unlock_and_destroy();
    fx.client(intruder).flush();
    for _ in 0..5 {
        fx.dispatch();
    }
    fx.roundtrip(locker);

    assert!(
        fx.server.state.session_locked,
        "a second client must not be able to unlock a live lock"
    );
    assert_eq!(fx.server.state.lock_surfaces.len(), 1);
}

#[test]
fn a_new_locker_can_take_over_after_the_old_one_died() {
    let (mut fx, id, keep) = locked_by_live_client();
    drop(keep);
    fx.kill_client(id);
    assert!(fx.server.state.session_locked);

    let relocker = fx.add_client();
    let lock = fx.client(relocker).create_session_lock();
    fx.roundtrip(relocker);
    assert!(fx.server.state.session_locked);

    lock.unlock_and_destroy();
    fx.client(relocker).flush();
    fx.roundtrip(relocker);
    assert!(
        !fx.server.state.session_locked,
        "a replacement locker owns the lock and can release it"
    );
}

#[test]
fn removing_the_focused_monitor_moves_focus_to_a_remaining_lock_surface() {
    // Lid closed with the external monitor docked while locked: the lock
    // surface holding keyboard focus goes away with its output. Keyboard
    // focus has to move to the lock surface that is left, or the password
    // prompt there never sees a key until the pointer happens to move.
    use crate::state::FocusTarget;

    let mut fx = Fixture::new();
    fx.add_keyboard();
    fx.add_output("eDP-1", (1920, 1080));
    fx.add_output("DP-1", (1920, 1080));
    let id = fx.add_client();

    let lock = fx.client(id).create_session_lock();
    let mut kept = Vec::new();
    for n in 0..2 {
        let (_compositor, surface) = fx.client(id).create_surface();
        let output = fx.client(id).bind_output_nth(n);
        let lock_surface = fx.client(id).create_lock_surface(&lock, &surface, &output);
        fx.roundtrip(id);
        let buffer = fx.client(id).create_shm_buffer(1920, 1080);
        surface.attach(Some(&buffer), 0, 0);
        surface.commit();
        fx.client(id).flush();
        fx.roundtrip(id);
        kept.push((surface, output, lock_surface, buffer));
    }
    assert_eq!(fx.server.state.lock_surfaces.len(), 2);

    let focused_output = |fx: &mut Fixture| {
        let focus = fx
            .server
            .state
            .seat
            .get_keyboard()
            .and_then(|k| k.current_focus());
        let Some(FocusTarget::SessionLock(focused)) = focus else {
            return None;
        };
        fx.server
            .state
            .lock_surfaces
            .iter()
            .find(|(_, s)| s == &focused)
            .map(|(o, _)| o.clone())
    };

    let before = focused_output(&mut fx).expect("a lock surface holds keyboard focus");
    fx.server.state.remove_output(&before);

    let after = focused_output(&mut fx)
        .expect("focus must move to the lock surface on the remaining monitor");
    assert_ne!(after, before);
}

/// A locked output that changes scale (or mode / transform, e.g. kanshi
/// reacting to a dock while locked) must re-configure its lock surface to
/// the new logical size; before, the surface kept its first size and the
/// rest of the output stayed black (or showed the desktop with
/// `allow_lock_transparent`).
#[test]
fn a_lock_surface_follows_its_outputs_size() {
    use crate::protocols::output_management::{OutputManagementHandler, PendingHeadConfig};
    let (mut fx, id, _keep) = locked_by_live_client();
    let size = |fx: &Fixture| {
        fx.server.state.lock_surfaces[0]
            .1
            .with_pending_state(|s| s.size)
            .map(|s| (s.w, s.h))
    };
    assert_eq!(size(&fx), Some((1920, 1080)));

    let pending = [(
        "DP-1".to_string(),
        PendingHeadConfig::for_test(Some(2.0), None, None),
    )]
    .into_iter()
    .collect();
    let reply = crate::protocols::output_management::ModeReply::new(|_| {});
    assert!(fx.server.state.apply_output_pending(pending, &reply));
    fx.roundtrip(id);

    assert_eq!(size(&fx), Some((960, 540)));
}

#[test]
fn a_failed_respawn_is_retried_even_when_the_loop_is_otherwise_idle() {
    let mut fx = locked_with_a_dead_locker();
    let before = spawns();
    fx.server.state.check_lock_owner(std::time::Instant::now());
    assert_eq!(spawns(), before + 1);
    // No keys, frames or clients wake the loop after the failed start.
    std::thread::sleep(
        crate::state::lock_guard::SPAWN_GRACE + std::time::Duration::from_millis(100),
    );
    fx.dispatch();
    assert_eq!(spawns(), before + 2, "the retry timer wakes the idle loop");
    assert!(fx.server.state.session_locked);
}

/// Locking cancels a window drag in progress (niri 2b0cb065): the grab
/// ends and the window isn't left flagged mid-drag, so tiling repacks it.
#[test]
fn locking_cancels_a_window_drag() {
    let mut fx = Fixture::new();
    fx.add_output("DP-1", (1920, 1080));
    fx.add_keyboard();
    let _window = super::repaint::map_window(&mut fx);
    fx.server.state.start_interactive_move();
    assert!(fx.server.state.clients[0].interactive_grab, "dragging");
    let pointer = fx.server.state.seat.get_pointer().unwrap();
    assert!(pointer.is_grabbed());

    let id = fx.add_client();
    let _lock = fx.client(id).create_session_lock();
    fx.roundtrip(id);
    fx.dispatch();

    assert!(!pointer.is_grabbed(), "the grab is gone");
    assert!(
        !fx.server.state.clients[0].interactive_grab,
        "and the window isn't left mid-drag"
    );
}
