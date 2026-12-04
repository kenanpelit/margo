//! logind's `PrepareForSleep` → `MargoState::prepare_for_sleep` (niri
//! 04e36733). The power key press that wakes the machine arrives as an
//! ordinary key press after resume; with the power key bound (a session
//! menu, `spawn systemctl suspend`) it would act right away — suspend
//! again, or pop a menu over the unlock screen. margo ignores power-key
//! binds while asleep and for a few seconds after waking (GNOME waits the
//! same 3 s: the press can come after logind says the system is up).
//!
//! A blocking zbus signal iterator on its own thread forwards each signal
//! (`true` = going to sleep, `false` = woke up) over a calloop channel.
//! Best-effort, like `logind_unlock`: no system bus just means the guard
//! isn't there.

use zbus::blocking::{Connection, Proxy};

/// Start the listener thread; every `PrepareForSleep(start)` sends `start`.
pub fn start(tx: calloop::channel::Sender<bool>) {
    let spawned = std::thread::Builder::new()
        .name("logind-sleep".into())
        .spawn(move || {
            if let Err(e) = listen(&tx) {
                tracing::warn!(error = %e, "logind: no PrepareForSleep listener");
            }
        });
    if let Err(e) = spawned {
        tracing::warn!(error = %e, "logind: could not start the PrepareForSleep thread");
    }
}

fn listen(tx: &calloop::channel::Sender<bool>) -> anyhow::Result<()> {
    let conn = Connection::system()?;
    let manager = Proxy::new(
        &conn,
        "org.freedesktop.login1",
        "/org/freedesktop/login1",
        "org.freedesktop.login1.Manager",
    )?;
    for signal in manager.receive_signal("PrepareForSleep")? {
        let Ok(start) = signal.body().deserialize::<bool>() else {
            continue;
        };
        if tx.send(start).is_err() {
            break;
        }
    }
    Ok(())
}
