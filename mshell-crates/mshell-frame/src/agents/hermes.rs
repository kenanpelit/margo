//! Hermes Agent's usage and sessions, read from its own session store
//! (`$HERMES_HOME/state.db`, else `~/.hermes/state.db`: SQLite, opened
//! read-only). A machine without the store has no Hermes in the menu.
//!
//! Hermes counts tokens per session and model, not per message, and a session
//! can run for weeks. [`usage`] spreads each count over the half hours in which
//! that model was in use, weighted by the replies stored for them: the sum is
//! exact, the share of a single day is an estimate.

use super::history::{DayOf, DayUsage};
use super::pricing::BilledTokens;
use rusqlite::{Connection, OpenFlags, params};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Replies are counted per this many seconds: fine enough for the local hour
/// in zones that are half an hour off.
const SLOT_SECS: i64 = 1800;

/// Sessions nobody sat in front of: scheduled runs, helpers of another session.
const UNATTENDED: &str = "'cron','subagent','oneshot','webhook','push','kanban','tool'";

/// A saved Hermes conversation.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct HermesSession {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) cwd: String,
    pub(crate) last_ms: i64,
    pub(crate) messages: u32,
    /// A turn of it is running, in some window or on some platform.
    pub(crate) working: bool,
}

/// The session store, when Hermes has one here.
pub(crate) fn store() -> Option<PathBuf> {
    let dir = std::env::var_os("HERMES_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| Some(margo_fs::xdg::home()?.join(".hermes")))?;
    Some(dir.join("state.db")).filter(|db| db.is_file())
}

fn open(db: &Path) -> rusqlite::Result<Connection> {
    let c = Connection::open_with_flags(
        db,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    c.busy_timeout(Duration::from_millis(500))?;
    Ok(c)
}

/// The conversations last used, newest first. Blocking.
pub(crate) fn recent(db: &Path, limit: usize, now_ms: i64) -> rusqlite::Result<Vec<HermesSession>> {
    let c = open(db)?;
    let working = working(&c, now_ms).unwrap_or_default();
    let mut st = c.prepare(&format!(
        "SELECT id, coalesce(title, ''), coalesce(cwd, ''), message_count, \
                coalesce(last_activity_at, ended_at, started_at) AS last \
         FROM sessions \
         WHERE message_count > 0 AND parent_session_id IS NULL \
           AND coalesce(hidden, 0) = 0 AND coalesce(archived, 0) = 0 \
           AND source NOT IN ({UNATTENDED}) \
         ORDER BY last DESC LIMIT ?1"
    ))?;
    st.query_map(params![limit as i64], |r| {
        let id: String = r.get(0)?;
        Ok(HermesSession {
            working: working.contains(&id),
            id,
            title: r.get(1)?,
            cwd: r.get(2)?,
            messages: r.get(3)?,
            last_ms: (r.get::<_, f64>(4)? * 1000.0) as i64,
        })
    })?
    .collect()
}

/// Conversations with a turn running: Hermes holds a lease on each, which also
/// keeps a second window from writing to it. An older store has no such table.
fn working(c: &Connection, now_ms: i64) -> rusqlite::Result<Vec<String>> {
    let mut st =
        c.prepare("SELECT conversation_id FROM session_turn_leases WHERE expires_at > ?1")?;
    st.query_map(params![now_ms as f64 / 1000.0], |r| r.get(0))?
        .collect()
}

/// Split `total` in proportion to `weights`; the parts add up to it exactly.
fn split(total: u64, weights: &[u64]) -> Vec<u64> {
    let sum: u128 = weights.iter().map(|w| u128::from(*w)).sum();
    let (mut seen, mut given) = (0u128, 0u64);
    weights
        .iter()
        .map(|w| {
            seen += u128::from(*w);
            let upto = (u128::from(total) * seen).checked_div(sum).unwrap_or(0) as u64;
            let part = upto - given;
            given = upto;
            part
        })
        .collect()
}

/// `(slot, replies)` of one session, oldest first.
type Replies = Vec<(i64, u64)>;

/// The slots of `replies` in which a count that ran from `first` to `last`
/// (unix seconds) can have been used; its last moment when none is stored.
fn slots_between(replies: &Replies, first: f64, last: f64) -> Replies {
    let (a, b) = (first as i64 / SLOT_SECS, last as i64 / SLOT_SECS);
    let hit: Replies = replies
        .iter()
        .copied()
        .filter(|(slot, _)| (a..=b).contains(slot))
        .collect();
    if hit.is_empty() { vec![(b, 1)] } else { hit }
}

/// Tokens per `(local day, folder)` of every session used since `from_ms`,
/// helpers and scheduled runs included: they are billed like any other. Days
/// before `from_ms` appear too, with what the older part of a session used.
/// Blocking.
pub(crate) fn usage(
    db: &Path,
    from_ms: i64,
    day_of: &DayOf,
) -> rusqlite::Result<BTreeMap<(String, String), DayUsage>> {
    let c = open(db)?;
    let mut counts = c.prepare(
        "SELECT u.session_id, u.model, coalesce(s.cwd, ''), \
                u.input_tokens, u.output_tokens, u.cache_read_tokens, u.cache_write_tokens, \
                coalesce(u.first_seen, s.started_at), \
                coalesce(u.last_seen, s.last_activity_at, s.ended_at, s.started_at) AS last \
         FROM session_model_usage u JOIN sessions s ON s.id = u.session_id \
         WHERE last >= ?1",
    )?;
    let mut stored = c.prepare(&format!(
        "SELECT CAST(timestamp / {SLOT_SECS} AS INTEGER) AS slot, count(*) \
         FROM messages WHERE session_id = ?1 AND role = 'assistant' \
         GROUP BY slot ORDER BY slot"
    ))?;
    let mut replies: HashMap<String, Replies> = HashMap::new();
    let mut out: BTreeMap<(String, String), DayUsage> = BTreeMap::new();
    let mut rows = counts.query(params![from_ms as f64 / 1000.0])?;
    while let Some(r) = rows.next()? {
        let (session, model, cwd): (String, String, String) = (r.get(0)?, r.get(1)?, r.get(2)?);
        let n = |i: usize| r.get::<_, i64>(i).map(|v| v.max(0) as u64);
        let kinds = [n(3)?, n(4)?, n(5)?, n(6)?];
        let (first, last): (f64, f64) = (r.get(7)?, r.get(8)?);
        if !replies.contains_key(&session) {
            let of: Replies = stored
                .query_map(params![session], |r| {
                    Ok((r.get(0)?, r.get::<_, i64>(1)?.max(0) as u64))
                })?
                .collect::<rusqlite::Result<_>>()?;
            for (slot, count) in &of {
                if let Some((day, _)) = day_of(slot * SLOT_SECS * 1000) {
                    let d = out.entry((day, cwd.clone())).or_default();
                    d.totals.messages += *count as u32;
                }
            }
            replies.insert(session.clone(), of);
        }
        if kinds.iter().all(|k| *k == 0) {
            continue;
        }
        let slots = slots_between(&replies[&session], first, last);
        let weights: Vec<u64> = slots.iter().map(|(_, w)| *w).collect();
        let parts = kinds.map(|k| split(k, &weights));
        for (i, (slot, _)) in slots.iter().enumerate() {
            let Some((day, hour)) = day_of(slot * SLOT_SECS * 1000) else {
                continue;
            };
            let t = BilledTokens {
                input: parts[0][i],
                output: parts[1][i],
                cache_read: parts[2][i],
                cache_write_5m: parts[3][i],
                cache_write_1h: 0,
            };
            out.entry((day, cwd.clone()))
                .or_default()
                .count(&model, hour, &t);
        }
    }
    Ok(out)
}

/// `hermes` on PATH, else the installer's `~/.local/bin/hermes` (mshell runs
/// under systemd and may not see the login shell's PATH).
fn binary() -> Option<String> {
    margo_fs::path::find_in_path("hermes")
        .or_else(|| Some(margo_fs::xdg::home()?.join(".local/bin/hermes")).filter(|p| p.is_file()))
        .map(|p| p.to_string_lossy().into_owned())
}

/// What the terminal runs. The folder and the id travel as arguments of
/// `sh -c`, never inside the script.
fn resume_command(hermes: &str, cwd: &str, id: &str) -> Vec<String> {
    let script = "cd \"$1\" 2>/dev/null; exec \"$2\" --resume \"$3\"";
    ["sh", "-c", script, "sh", cwd, hermes, id]
        .map(String::from)
        .to_vec()
}

/// Open a terminal that goes on with conversation `id`. An error is a short
/// reason to show.
pub(crate) fn resume(id: &str, cwd: &str) -> Result<(), String> {
    use mshell_process::SpawnReaped;
    let hermes = binary().ok_or("hermes is not installed")?;
    let (term, mut cmd) =
        mshell_process::terminal::command(&resume_command(&hermes, cwd, id), "hermes")
            .map_err(|e| e.to_string())?;
    cmd.spawn_reaped()
        .map(|_| ())
        .map_err(|e| format!("{term}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::history::tests::utc;

    /// 2026-12-17 00:00 UTC.
    const DAY: i64 = 1_797_465_600;

    /// The columns read here, as Hermes 2026-12 creates them.
    fn store_with(rows: &str) -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("state.db");
        let c = Connection::open(&db).unwrap();
        c.execute_batch(
            "CREATE TABLE sessions (id TEXT PRIMARY KEY, source TEXT NOT NULL, title TEXT, cwd TEXT,
                parent_session_id TEXT, started_at REAL NOT NULL, ended_at REAL, last_activity_at REAL,
                message_count INTEGER DEFAULT 0, hidden INTEGER, archived INTEGER);
             CREATE TABLE messages (id INTEGER PRIMARY KEY, session_id TEXT, role TEXT, timestamp REAL);
             CREATE TABLE session_model_usage (session_id TEXT NOT NULL, model TEXT NOT NULL,
                input_tokens INTEGER NOT NULL DEFAULT 0, output_tokens INTEGER NOT NULL DEFAULT 0,
                cache_read_tokens INTEGER NOT NULL DEFAULT 0, cache_write_tokens INTEGER NOT NULL DEFAULT 0,
                first_seen REAL, last_seen REAL);",
        )
        .unwrap();
        c.execute_batch(rows).unwrap();
        (dir, db)
    }

    #[test]
    fn split_adds_up_and_follows_the_weights() {
        assert_eq!(split(10, &[1, 1, 1]), [3, 3, 4]);
        assert_eq!(split(100, &[3, 1]), [75, 25]);
        assert_eq!(split(7, &[0, 0]), [0, 0]);
        assert_eq!(
            split(u64::MAX, &[2, 1]).iter().sum::<u64>(),
            u64::MAX,
            "no overflow"
        );
    }

    #[test]
    fn a_long_session_is_spread_over_its_days_and_models() {
        let (d1, d2) = (DAY + 9 * 3600, DAY + 86_400 + 21 * 3600);
        let (_dir, db) = store_with(&format!(
            "INSERT INTO sessions VALUES ('a','local','T','/w',NULL,{d1},NULL,{d2},4,0,0);
             INSERT INTO messages (session_id, role, timestamp) VALUES
                ('a','user',{d1}),('a','assistant',{d1}),('a','assistant',{d1}+5),
                ('a','assistant',{d1}+9),('a','assistant',{d2});
             INSERT INTO session_model_usage VALUES
                ('a','claude-opus-5-5',0,400,0,0,{d1},{d2}),
                ('a','claude-opus-5-6',10,20,30,40,{d2},{d2});"
        ));
        let got = usage(&db, DAY * 1000, &utc).unwrap();
        let day = |d: &str| &got[&(d.to_string(), "/w".to_string())];
        assert_eq!(got.len(), 2);
        assert_eq!(day("2026-12-17").totals.tokens(), 300, "3 of 4 replies");
        assert_eq!(day("2026-12-17").totals.messages, 3);
        assert_eq!(day("2026-12-17").hours[9], 300);
        assert_eq!(
            day("2026-12-18").totals.tokens(),
            200,
            "the newer model counts only where it ran"
        );
        assert_eq!(day("2026-12-18").hours[21], 200);
        // Used before the asked range: not read at all.
        assert!(usage(&db, (d2 + 60) * 1000, &utc).unwrap().is_empty());
    }

    #[test]
    fn a_count_without_replies_lands_on_its_last_moment() {
        let (_dir, db) = store_with(&format!(
            "INSERT INTO sessions VALUES ('a','cron','T',NULL,NULL,{DAY},{DAY}+60,NULL,1,0,0);
             INSERT INTO session_model_usage VALUES ('a','m',5,0,0,0,NULL,NULL);"
        ));
        let got = usage(&db, DAY * 1000, &utc).unwrap();
        let d = &got[&("2026-12-17".to_string(), String::new())];
        assert_eq!((d.totals.tokens(), d.totals.messages), (5, 0));
    }

    #[test]
    fn recent_lists_conversations_only_newest_first() {
        let (_dir, db) = store_with(
            "INSERT INTO sessions VALUES
                ('old','cli','Old','/w',NULL,10,20,NULL,2,0,0),
                ('new','local',NULL,NULL,NULL,10,NULL,50.5,3,0,0),
                ('cron','cron','C','/w',NULL,60,61,NULL,9,0,0),
                ('child','local','K','/w','new',60,61,NULL,9,0,0),
                ('empty','cli','E','/w',NULL,60,61,NULL,0,0,0),
                ('gone','cli','G','/w',NULL,60,61,NULL,4,0,1);",
        );
        let got = recent(&db, 10, 1_000_000).unwrap();
        let ids: Vec<&str> = got.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["new", "old"]);
        assert_eq!((got[0].last_ms, got[0].title.as_str()), (50_500, ""));
        assert!(!got[0].working, "no lease table in an older store");
        assert_eq!(recent(&db, 1, 0).unwrap().len(), 1);
        Connection::open(&db)
            .unwrap()
            .execute_batch(
                "CREATE TABLE session_turn_leases (conversation_id TEXT PRIMARY KEY, expires_at REAL);
                 INSERT INTO session_turn_leases VALUES ('new', 1100), ('old', 900);",
            )
            .unwrap();
        let got = recent(&db, 10, 1_000_000).unwrap();
        assert!(got[0].working, "its lease is alive");
        assert!(!got[1].working, "its lease ran out");
    }

    #[test]
    fn an_unknown_schema_is_an_error_and_not_a_zero() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("state.db");
        Connection::open(&db)
            .unwrap()
            .execute_batch("CREATE TABLE other (x)")
            .unwrap();
        assert!(usage(&db, 0, &utc).is_err());
        assert!(recent(&db, 5, 0).is_err());
    }

    #[test]
    fn the_resume_script_never_contains_the_folder_or_the_id() {
        let c = resume_command("/bin/hermes", "/a b\"; rm -rf x", "id$(x)");
        assert!(!c[2].contains("rm -rf") && !c[2].contains("id$"));
        assert_eq!(&c[4..], ["/a b\"; rm -rf x", "/bin/hermes", "id$(x)"]);
    }
}
