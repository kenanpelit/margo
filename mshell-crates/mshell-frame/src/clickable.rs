//! Notifications that do something when they are clicked.
//!
//! One task sends them over one bus connection and listens for the answer,
//! so an unanswered notification parks no thread and holds no connection
//! of its own. A click on the notification and its button do the same.

use futures::StreamExt;
use mshell_process::desktop::{Notice, Urgency};
use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use tokio::sync::mpsc;
use tracing::warn;
use zbus::zvariant::Value;

/// Notifications that are still listened to; the oldest is forgotten first.
const MAX_TRACKED: usize = 64;

/// What a click does. Runs on a blocking thread.
type Click = Box<dyn FnOnce() + Send>;

struct Item {
    notice: Notice,
    /// The button's label and what it does.
    click: Option<(&'static str, Click)>,
}

static QUEUE: Mutex<Option<mpsc::UnboundedSender<Item>>> = Mutex::new(None);

/// Show `notice`; a click on it or on its `label` button runs `click`. A
/// notice with a `replace` tag takes the place of the last one with it.
pub(crate) fn show(notice: Notice, label: &'static str, click: impl FnOnce() + Send + 'static) {
    push(Item {
        notice,
        click: Some((label, Box::new(click))),
    });
}

/// Show `notice` with nothing to click, in order with the others.
pub(crate) fn show_plain(notice: Notice) {
    push(Item {
        notice,
        click: None,
    });
}

fn push(item: Item) {
    // Unit tests exercise code that notifies; don't pop real notifications
    // in the developer's session.
    if cfg!(test) {
        return;
    }
    let mut queue = QUEUE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let item = match queue.as_ref() {
        Some(tx) => match tx.send(item) {
            Ok(()) => return,
            // The task ended, there was no notification service. Try again.
            Err(e) => e.0,
        },
        None => item,
    };
    let (tx, rx) = mpsc::unbounded_channel();
    let _ = tx.send(item);
    *queue = Some(tx);
    mshell_services::tokio_rt_spawn(run(rx));
}

#[zbus::proxy(
    interface = "org.freedesktop.Notifications",
    default_service = "org.freedesktop.Notifications",
    default_path = "/org/freedesktop/Notifications"
)]
trait Notifications {
    #[allow(clippy::too_many_arguments)]
    fn notify(
        &self,
        app_name: &str,
        replaces_id: u32,
        app_icon: &str,
        summary: &str,
        body: &str,
        actions: &[&str],
        hints: HashMap<&str, Value<'_>>,
        expire_timeout: i32,
    ) -> zbus::Result<u32>;

    #[zbus(signal)]
    fn action_invoked(&self, id: u32, action_key: String) -> zbus::Result<()>;

    #[zbus(signal)]
    fn notification_closed(&self, id: u32, reason: u32) -> zbus::Result<()>;
}

struct Shown {
    id: u32,
    tag: Option<String>,
    click: Option<Click>,
}

/// The notifications on show, oldest first.
#[derive(Default)]
struct Open(VecDeque<Shown>);

impl Open {
    /// The id a notice with `tag` replaces; 0 = none, as in the protocol.
    fn replaces(&self, tag: Option<&str>) -> u32 {
        let same = |s: &&Shown| tag.is_some() && s.tag.as_deref() == tag;
        self.0.iter().rev().find(same).map_or(0, |s| s.id)
    }

    fn shown(&mut self, id: u32, tag: Option<String>, click: Option<Click>) {
        self.closed(id);
        self.0.push_back(Shown { id, tag, click });
        while self.0.len() > MAX_TRACKED {
            self.0.pop_front();
        }
    }

    /// The click of notification `id`, once.
    fn take(&mut self, id: u32, action: &str) -> Option<Click> {
        if !matches!(action, "default" | "open") {
            return None;
        }
        self.0.iter_mut().find(|s| s.id == id)?.click.take()
    }

    fn closed(&mut self, id: u32) {
        self.0.retain(|s| s.id != id);
    }
}

/// Body text is markup for many servers: escape it.
fn escape_markup(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn hints(notice: &Notice) -> HashMap<&'static str, Value<'_>> {
    let urgency: u8 = match notice.urgency {
        Urgency::Low => 0,
        Urgency::Normal => 1,
        Urgency::Critical => 2,
    };
    let mut hints = HashMap::from([("urgency", Value::from(urgency))]);
    if let Some(category) = &notice.category {
        hints.insert("category", Value::from(category.as_str()));
    }
    if notice.silent {
        hints.insert("suppress-sound", Value::from(true));
    }
    hints
}

async fn run(mut rx: mpsc::UnboundedReceiver<Item>) {
    let proxy = async {
        let conn = zbus::Connection::session().await?;
        NotificationsProxy::new(&conn).await
    };
    let proxy = match proxy.await {
        Ok(p) => p,
        Err(e) => {
            warn!(error = %e, "no notification service");
            return;
        }
    };
    let (Ok(mut invoked), Ok(mut closed)) = (
        proxy.receive_action_invoked().await,
        proxy.receive_notification_closed().await,
    ) else {
        warn!("could not listen for notification actions");
        return;
    };
    let mut open = Open::default();
    loop {
        tokio::select! {
            item = rx.recv() => {
                let Some(Item { notice, click }) = item else { return };
                let (label, click) = click.unzip();
                let actions: &[&str] = match label {
                    Some(label) => &["default", label, "open", label],
                    None => &[],
                };
                let sent = proxy
                    .notify(
                        &notice.app,
                        open.replaces(notice.replace_tag.as_deref()),
                        notice.icon.as_deref().unwrap_or_default(),
                        &notice.summary,
                        &escape_markup(&notice.body),
                        actions,
                        hints(&notice),
                        notice.timeout_ms.map_or(-1, |ms| i32::try_from(ms).unwrap_or(-1)),
                    )
                    .await;
                match sent {
                    Ok(id) => open.shown(id, notice.replace_tag, click),
                    Err(e) => warn!(error = %e, app = %notice.app, "notification failed"),
                }
            }
            Some(signal) = invoked.next() => {
                if let Ok(a) = signal.args()
                    && let Some(click) = open.take(a.id, &a.action_key)
                {
                    tokio::task::spawn_blocking(click);
                }
            }
            Some(signal) = closed.next() => {
                if let Ok(a) = signal.args() {
                    open.closed(a.id);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};

    fn click(n: &Arc<AtomicU32>) -> Option<Click> {
        let n = n.clone();
        Some(Box::new(move || {
            n.fetch_add(1, Ordering::Relaxed);
        }))
    }

    #[test]
    fn a_click_runs_once_and_only_for_its_own_notification() {
        let n = Arc::new(AtomicU32::new(0));
        let mut open = Open::default();
        open.shown(7, None, click(&n));
        open.shown(8, None, None);
        assert!(open.take(9, "default").is_none(), "somebody else's");
        assert!(open.take(8, "default").is_none(), "nothing to click");
        assert!(open.take(7, "reply").is_none(), "not our action");
        open.take(7, "open").unwrap()();
        assert!(open.take(7, "default").is_none(), "already done");
        assert_eq!(n.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn a_tag_replaces_the_last_notice_with_it_while_it_is_open() {
        let mut open = Open::default();
        assert_eq!(open.replaces(Some("a")), 0);
        open.shown(1, Some("a".into()), None);
        open.shown(2, Some("b".into()), None);
        open.shown(3, None, None);
        assert_eq!(open.replaces(Some("a")), 1);
        assert_eq!(open.replaces(None), 0, "untagged ones stay side by side");
        open.shown(1, Some("a".into()), None);
        assert_eq!(open.0.len(), 3, "the same id is the same notification");
        open.closed(1);
        assert_eq!(open.replaces(Some("a")), 0);
    }

    #[test]
    fn only_so_many_are_listened_to() {
        let n = Arc::new(AtomicU32::new(0));
        let mut open = Open::default();
        for id in 1..=MAX_TRACKED as u32 + 1 {
            open.shown(id, None, click(&n));
        }
        assert!(open.take(1, "default").is_none());
        assert!(open.take(2, "default").is_some());
    }

    #[test]
    fn the_hints_carry_what_the_notice_asks_for() {
        let plain = Notice::new("App", "s", "b");
        assert_eq!(hints(&plain).len(), 1);
        let n = plain
            .urgency(Urgency::Critical)
            .category("im.received")
            .silent();
        let h = hints(&n);
        assert_eq!(h["urgency"], Value::from(2u8));
        assert_eq!(h["category"], Value::from("im.received"));
        assert_eq!(h["suppress-sound"], Value::from(true));
    }

    #[test]
    fn markup_in_a_title_stays_text() {
        assert_eq!(escape_markup("a<b> & c"), "a&lt;b&gt; &amp; c");
    }
}
