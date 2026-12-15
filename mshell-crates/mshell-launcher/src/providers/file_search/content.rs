//! `fc <text>` — search inside files (the file-search plugin's Content tab).
//!
//! Runs `rg` (else GNU `grep`) over the `fs` search folders (home, plus the
//! extra folders in "Home + folders" mode; never all of `/`) off the GTK
//! thread, latest query wins. Fixed text by default; `re:` starts a regular
//! expression. Smart case: a lower-case query ignores case, one with a
//! capital letter does not.
//!
//! Bounded so it never hangs or floods: it starts once typing pauses and
//! the query has [`MIN_CHARS`], runs under `nice` and `timeout`
//! ([`TIMEOUT_SECS`]), keeps at most [`MAX_HITS`] matches and
//! [`PER_FILE`] per file, skips files over 2 MiB and binaries; `rg` also
//! honours `.gitignore`, stays on one file system and follows links to
//! folders (as `fs` does for home). A newer query stops the older search.
//!
//! | Key | Action |
//! |---|---|
//! | Enter | open the file in the editor at the matched line ([`editor_argv`]) |
//! | Ctrl+Enter | reveal the file in the file manager |

use super::reveal_path;
use crate::item::LauncherItem;
use crate::notify::toast;
use crate::provider::{Provider, RefreshNotifier};
use crate::providers::tools::tildify;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const NAME: &str = "File contents";
const PREFIX: &str = "fc";
/// Shorter queries match nearly every file; nothing runs below this.
pub const MIN_CHARS: usize = 3;
/// Matches kept per search.
pub const MAX_HITS: usize = 400;
/// Matches kept per file.
pub const PER_FILE: usize = 5;
/// A search stops by itself after this, keeping what it found.
pub const TIMEOUT_SECS: u64 = 25;
/// Typing pause before a search starts.
const DEBOUNCE: Duration = Duration::from_millis(350);
/// Rows shown (the launcher list is not a results browser).
const SHOWN: usize = 60;

/// What the user asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentQuery {
    pub text: String,
    /// `re:` prefix: a regular expression, else fixed text.
    pub regex: bool,
}

/// `re:foo.*bar` → regex, anything else → fixed text; `None` when shorter
/// than [`MIN_CHARS`].
pub fn parse_query(raw: &str) -> Option<ContentQuery> {
    let raw = raw.trim();
    let (text, regex) = match raw.strip_prefix("re:") {
        Some(rest) => (rest.trim(), true),
        None => (raw, false),
    };
    (text.chars().count() >= MIN_CHARS).then(|| ContentQuery {
        text: text.to_string(),
        regex,
    })
}

/// The search engine on this machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    Ripgrep,
    Grep,
}

/// One match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub path: String,
    pub line: u32,
    pub text: String,
}

/// The engine's argv (no `nice` / `timeout` wrapper). Output is
/// `path NUL line:text`, so paths with `:` parse ([`parse_line`]).
pub fn engine_argv(engine: Engine, q: &ContentQuery, roots: &[PathBuf]) -> Vec<String> {
    let mut argv: Vec<String> = match engine {
        Engine::Ripgrep => [
            "rg",
            "--null",
            "--line-number",
            "--no-heading",
            "--color=never",
            "--smart-case",
            "--follow",
            "--one-file-system",
            "--max-filesize=2M",
            "--max-columns=300",
            "--max-columns-preview",
        ]
        .map(String::from)
        .to_vec(),
        Engine::Grep => {
            let mut v: Vec<String> = ["grep", "-rnIZ", "--exclude-dir=.git"]
                .map(String::from)
                .to_vec();
            // grep has no smart case: ignore case for an all-lower query.
            if !q.text.chars().any(char::is_uppercase) {
                v.push("-i".into());
            }
            v
        }
    };
    argv.push(format!("--max-count={PER_FILE}"));
    match (engine, q.regex) {
        (_, false) => argv.push("-F".into()),
        (Engine::Grep, true) => argv.push("-E".into()),
        // rg's default syntax is the regex.
        (Engine::Ripgrep, true) => {}
    }
    argv.push("--".into());
    argv.push(q.text.clone());
    argv.extend(roots.iter().map(|r| r.display().to_string()));
    argv
}

/// One output line → a hit. The text is trimmed and capped.
pub fn parse_line(line: &str) -> Option<Hit> {
    let (path, rest) = line.split_once('\0')?;
    let (num, text) = rest.split_once(':')?;
    let text = text.trim();
    Some(Hit {
        path: path.to_string(),
        line: num.parse().ok()?,
        text: text.chars().take(200).collect(),
    })
}

/// The editor for "open at the line": the configured one, else `$VISUAL`,
/// `$EDITOR`, else the first of nvim / vim / hx / nano / code installed.
pub fn pick_editor(
    configured: &str,
    env: impl Fn(&str) -> Option<String>,
    on_path: impl Fn(&str) -> bool,
) -> Option<String> {
    let configured = configured.trim();
    if !configured.is_empty() {
        return Some(configured.to_string());
    }
    for var in ["VISUAL", "EDITOR"] {
        if let Some(v) = env(var).filter(|v| !v.trim().is_empty()) {
            return Some(v.trim().to_string());
        }
    }
    ["nvim", "vim", "hx", "nano", "code"]
        .into_iter()
        .find(|e| on_path(e))
        .map(String::from)
}

/// argv opening `path` at `line` in `editor`, and whether it needs a
/// terminal: GUI editors (`code`, `zed`, `subl`, …) open a window, the
/// rest run in the user's terminal. The editor may carry arguments
/// (`nvim -p`).
pub fn editor_argv(editor: &str, path: &str, line: u32) -> (Vec<String>, bool) {
    let mut argv: Vec<String> = editor.split_whitespace().map(String::from).collect();
    let name = argv
        .first()
        .and_then(|e| Path::new(e).file_name())
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_string();
    match name.as_str() {
        "code" | "codium" | "code-oss" | "vscodium" => {
            argv.extend(["-g".to_string(), format!("{path}:{line}")]);
            (argv, false)
        }
        "zed" | "zeditor" | "subl" | "sublime_text" => {
            argv.push(format!("{path}:{line}"));
            (argv, false)
        }
        "gedit" | "gnome-text-editor" | "kate" | "kwrite" | "mousepad" => {
            argv.extend([format!("+{line}"), path.to_string()]);
            (argv, false)
        }
        "hx" | "helix" | "micro" => {
            argv.push(format!("{path}:{line}"));
            (argv, true)
        }
        // vi / vim / nvim / nano / kak / emacs -nw … take `+line file`.
        _ => {
            argv.extend([format!("+{line}"), path.to_string()]);
            (argv, true)
        }
    }
}

/// Where and with what to search (re-read per query).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContentSettings {
    pub roots: Vec<PathBuf>,
    /// `launcher.file_search.content_editor` (empty: auto).
    pub editor: String,
}

#[derive(Default)]
struct State {
    /// The query (and roots) of the current search.
    key: Option<(ContentQuery, Vec<PathBuf>)>,
    generation: u64,
    hits: Vec<Hit>,
    running: bool,
    /// Stopped at [`MAX_HITS`] or the timeout.
    cut: bool,
    error: Option<String>,
}

type Shared = Arc<Mutex<State>>;

pub struct ContentSearchProvider {
    settings: Box<dyn Fn() -> ContentSettings>,
    state: Shared,
    notifier: Arc<Mutex<Option<RefreshNotifier>>>,
    home: PathBuf,
}

fn repaint(notifier: &Mutex<Option<RefreshNotifier>>) {
    if let Ok(n) = notifier.lock()
        && let Some(n) = n.as_ref()
    {
        n();
    }
}

/// Run one search; every result goes to `state` while generation `gen`
/// is still current, and a newer query stops it.
fn run_search(
    state: Shared,
    notifier: Arc<Mutex<Option<RefreshNotifier>>>,
    generation: u64,
    q: ContentQuery,
    roots: Vec<PathBuf>,
) {
    let current = |s: &State| s.generation == generation;
    std::thread::sleep(DEBOUNCE);
    if !state.lock().is_ok_and(|s| current(&s)) {
        return;
    }
    let engine = if margo_fs::path::on_path("rg") {
        Engine::Ripgrep
    } else {
        Engine::Grep
    };
    let mut argv = engine_argv(engine, &q, &roots);
    if margo_fs::path::on_path("timeout") {
        argv.splice(0..0, ["timeout".to_string(), format!("{TIMEOUT_SECS}")]);
    }
    if margo_fs::path::on_path("nice") {
        argv.splice(0..0, ["nice".to_string(), "-n10".to_string()]);
    }
    let started = Instant::now();
    let child = Command::new(&argv[0])
        .args(&argv[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => {
            if let Ok(mut s) = state.lock()
                && current(&s)
            {
                s.running = false;
                s.error = Some(format!("{}: {e}", argv[0]));
            }
            repaint(&notifier);
            return;
        }
    };
    let mut cut = false;
    if let Some(out) = child.stdout.take() {
        let mut last_paint = Instant::now();
        for line in BufReader::new(out).lines() {
            let Ok(line) = line else { break };
            let Some(hit) = parse_line(&line) else {
                continue;
            };
            let Ok(mut s) = state.lock() else { break };
            if !current(&s) {
                break;
            }
            s.hits.push(hit);
            if s.hits.len() >= MAX_HITS {
                cut = true;
                break;
            }
            drop(s);
            if last_paint.elapsed() > Duration::from_millis(250) {
                last_paint = Instant::now();
                repaint(&notifier);
            }
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    if let Ok(mut s) = state.lock()
        && current(&s)
    {
        s.running = false;
        s.cut = cut || started.elapsed() >= Duration::from_secs(TIMEOUT_SECS);
    }
    repaint(&notifier);
}

impl ContentSearchProvider {
    pub fn new(settings: Box<dyn Fn() -> ContentSettings>) -> Self {
        Self {
            settings,
            state: Arc::default(),
            notifier: Arc::default(),
            home: margo_fs::xdg::home().unwrap_or_else(|| PathBuf::from("/")),
        }
    }

    fn row(&self, id: &str, name: String, description: String, icon: &str) -> LauncherItem {
        LauncherItem {
            id: format!("fc:{id}"),
            name,
            description,
            icon: icon.into(),
            icon_is_path: false,
            score: 100.0,
            provider_name: NAME.into(),
            usage_key: None,
            on_activate: Rc::new(|| {}),
        }
    }

    /// Start a search for `key` unless it is the current one.
    fn ensure(&self, key: (ContentQuery, Vec<PathBuf>)) {
        let Ok(mut s) = self.state.lock() else { return };
        if s.key.as_ref() == Some(&key) {
            return;
        }
        s.generation += 1;
        s.key = Some(key.clone());
        s.hits.clear();
        s.running = true;
        s.cut = false;
        s.error = None;
        let generation = s.generation;
        drop(s);
        let (state, notifier) = (Arc::clone(&self.state), Arc::clone(&self.notifier));
        std::thread::spawn(move || run_search(state, notifier, generation, key.0, key.1));
    }

    fn hit_row(&self, hit: &Hit, editor: Option<String>) -> LauncherItem {
        let file = Path::new(&hit.path);
        let name = file
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| hit.path.clone());
        let parent = file
            .parent()
            .map(|p| tildify(p, &self.home))
            .unwrap_or_default();
        let (path, line) = (hit.path.clone(), hit.line);
        LauncherItem {
            id: format!("fc:hit:{}:{}", hit.line, hit.path),
            name: format!("{name}:{}  {}", hit.line, hit.text),
            description: parent,
            icon: "text-x-generic-symbolic".into(),
            icon_is_path: false,
            score: 100.0,
            provider_name: NAME.into(),
            usage_key: None,
            on_activate: Rc::new(move || open_in_editor(editor.as_deref(), &path, line)),
        }
    }
}

/// Open `path` at `line`: in the editor (a terminal one in the user's
/// terminal), else with the MIME default.
fn open_in_editor(editor: Option<&str>, path: &str, line: u32) {
    use mshell_process::SpawnReaped;
    let Some(editor) = editor else {
        let _ = mshell_process::desktop::open(path);
        return;
    };
    let (argv, terminal) = editor_argv(editor, path, line);
    let spawned = if terminal {
        mshell_process::terminal::command(&argv, "editor")
            .map_err(|e| e.to_string())
            .and_then(|(_, mut cmd)| cmd.spawn_reaped().map(|_| ()).map_err(|e| e.to_string()))
    } else {
        mshell_process::outliving_shell(&argv[0], &argv[1..], "editor")
            .spawn_reaped()
            .map(|_| ())
            .map_err(|e| e.to_string())
    };
    if let Err(e) = spawned {
        tracing::warn!(error = %e, editor, "content search: editor failed");
        toast("Files", format!("Could not open {path} in {editor}: {e}"));
    }
}

fn strip_prefix(query: &str) -> Option<&str> {
    let q = query.trim_start();
    if q == PREFIX {
        Some("")
    } else {
        q.strip_prefix(PREFIX)
            .filter(|r| r.starts_with(char::is_whitespace))
    }
}

impl Provider for ContentSearchProvider {
    fn name(&self) -> &str {
        NAME
    }

    fn category(&self) -> &str {
        "Search"
    }

    fn handles_search(&self) -> bool {
        false
    }

    fn handles_command(&self, query: &str) -> bool {
        strip_prefix(query).is_some()
    }

    fn commands(&self) -> Vec<LauncherItem> {
        vec![self.row(
            "palette",
            PREFIX.into(),
            "Search inside files (re: for a regex · Enter opens at the line · Ctrl+Enter reveals)"
                .into(),
            "system-search-symbolic",
        )]
    }

    fn search(&self, query: &str) -> Vec<LauncherItem> {
        let Some(rest) = strip_prefix(query) else {
            return Vec::new();
        };
        let settings = (self.settings)();
        let Some(q) = parse_query(rest) else {
            let folders = settings
                .roots
                .iter()
                .map(|r| tildify(r, &self.home))
                .collect::<Vec<_>>()
                .join(", ");
            return vec![self.row(
                "hint",
                format!("Type at least {MIN_CHARS} characters"),
                format!("Searches inside the files of {folders} · re: for a regex"),
                "system-search-symbolic",
            )];
        };
        self.ensure((q, settings.roots.clone()));
        let editor = pick_editor(
            &settings.editor,
            |v| std::env::var(v).ok(),
            margo_fs::path::on_path,
        );
        let Ok(s) = self.state.lock() else {
            return Vec::new();
        };
        let mut rows: Vec<LauncherItem> = s
            .hits
            .iter()
            .take(SHOWN)
            .map(|h| self.hit_row(h, editor.clone()))
            .collect();
        let status = if let Some(e) = &s.error {
            Some(("Search failed".to_string(), e.clone()))
        } else if s.running {
            Some((
                format!("Searching… {} matches so far", s.hits.len()),
                "Stops after 25 s or a new query".to_string(),
            ))
        } else if s.hits.is_empty() {
            Some(("No matches".to_string(), String::new()))
        } else if s.cut || s.hits.len() > SHOWN {
            Some((
                format!("Showing {} of {} matches", rows.len(), s.hits.len()),
                if s.cut {
                    "The search was cut short — narrow the query".to_string()
                } else {
                    "Narrow the query to see the rest".to_string()
                },
            ))
        } else {
            None
        };
        if let Some((name, desc)) = status {
            let mut row = self.row("status", name, desc, "system-search-symbolic");
            row.score = 99.0;
            rows.push(row);
        }
        rows
    }

    /// Ctrl+Enter → reveal the file in the file manager.
    fn alt_action(&self, item: &LauncherItem) -> Option<Rc<dyn Fn() + 'static>> {
        let rest = item.id.strip_prefix("fc:hit:")?;
        let (_, path) = rest.split_once(':')?;
        let path = path.to_string();
        Some(Rc::new(move || reveal_path(path.clone())))
    }

    fn keeps_open(&self, item: &LauncherItem, _alt: bool) -> bool {
        !item.id.starts_with("fc:hit:")
    }

    fn set_refresh_notifier(&mut self, notifier: RefreshNotifier) {
        if let Ok(mut slot) = self.notifier.lock() {
            *slot = Some(notifier);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(text: &str, regex: bool) -> ContentQuery {
        ContentQuery {
            text: text.into(),
            regex,
        }
    }

    #[test]
    fn short_queries_do_not_search_and_re_starts_a_regex() {
        assert_eq!(parse_query("ab"), None);
        assert_eq!(parse_query("  abc "), Some(q("abc", false)));
        assert_eq!(parse_query("re:fo+"), Some(q("fo+", true)));
        assert_eq!(parse_query("re:ab"), None);
    }

    #[test]
    fn ripgrep_is_bounded_and_fixed_text_by_default() {
        let roots = [PathBuf::from("/home/u")];
        let a = engine_argv(Engine::Ripgrep, &q("todo!", false), &roots);
        assert_eq!(a[0], "rg");
        for flag in [
            "--null",
            "--follow",
            "--max-filesize=2M",
            "--smart-case",
            "-F",
        ] {
            assert!(a.iter().any(|x| x == flag), "{flag} missing: {a:?}");
        }
        assert!(a.iter().any(|x| x == &format!("--max-count={PER_FILE}")));
        assert_eq!(&a[a.len() - 3..], ["--", "todo!", "/home/u"]);
        let re = engine_argv(Engine::Ripgrep, &q("fo+", true), &roots);
        assert!(!re.iter().any(|x| x == "-F"));
        assert!(!re.iter().any(|x| x.starts_with("--regexp")));
    }

    #[test]
    fn grep_ignores_case_only_for_lower_case_queries() {
        let roots = [PathBuf::from("/r")];
        let lower = engine_argv(Engine::Grep, &q("abc", false), &roots);
        assert!(lower.contains(&"-i".to_string()) && lower.contains(&"-F".to_string()));
        let upper = engine_argv(Engine::Grep, &q("Abc", true), &roots);
        assert!(!upper.contains(&"-i".to_string()) && upper.contains(&"-E".to_string()));
    }

    #[test]
    fn output_lines_parse_with_colons_in_the_path() {
        assert_eq!(
            parse_line("/a/b:c.txt\x0012:   let x = 1;  "),
            Some(Hit {
                path: "/a/b:c.txt".into(),
                line: 12,
                text: "let x = 1;".into(),
            })
        );
        assert_eq!(parse_line("no nul here"), None);
        assert_eq!(parse_line("/a\0x:text"), None);
    }

    #[test]
    fn the_editor_comes_from_settings_then_env_then_path() {
        let none = |_: &str| None;
        assert_eq!(pick_editor(" hx ", none, |_| false).as_deref(), Some("hx"));
        let env = |v: &str| (v == "EDITOR").then(|| "nano".to_string());
        assert_eq!(pick_editor("", env, |_| true).as_deref(), Some("nano"));
        assert_eq!(
            pick_editor("", none, |e| e == "vim").as_deref(),
            Some("vim")
        );
        assert_eq!(pick_editor("", none, |_| false), None);
    }

    #[test]
    fn editors_open_at_the_line() {
        assert_eq!(
            editor_argv("nvim", "/f.rs", 7),
            (vec!["nvim".into(), "+7".into(), "/f.rs".into()], true)
        );
        assert_eq!(
            editor_argv("hx", "/f.rs", 7),
            (vec!["hx".into(), "/f.rs:7".into()], true)
        );
        assert_eq!(
            editor_argv("/usr/bin/code", "/f.rs", 7),
            (
                vec!["/usr/bin/code".into(), "-g".into(), "/f.rs:7".into()],
                false
            )
        );
        assert_eq!(
            editor_argv("zed", "/f.rs", 7),
            (vec!["zed".into(), "/f.rs:7".into()], false)
        );
        assert_eq!(
            editor_argv("kak", "/f.rs", 7),
            (vec!["kak".into(), "+7".into(), "/f.rs".into()], true)
        );
    }

    #[test]
    fn short_queries_show_a_hint_and_never_search() {
        let p = ContentSearchProvider::new(Box::new(|| ContentSettings {
            roots: vec![PathBuf::from("/tmp")],
            editor: String::new(),
        }));
        assert!(p.handles_command("fc"));
        assert!(p.handles_command("fc  needle"));
        assert!(!p.handles_command("fcx"));
        let rows = p.search("fc ab");
        assert_eq!(rows.len(), 1);
        assert!(rows[0].name.starts_with("Type at least"));
        assert!(p.state.lock().unwrap().key.is_none());
    }

    #[test]
    fn hit_rows_reveal_their_file() {
        let p = ContentSearchProvider::new(Box::new(ContentSettings::default));
        let hit = Hit {
            path: "/x/y:z.md".into(),
            line: 3,
            text: "hello".into(),
        };
        let row = p.hit_row(&hit, None);
        assert_eq!(row.name, "y:z.md:3  hello");
        assert!(p.alt_action(&row).is_some());
        assert!(!p.keeps_open(&row, false));
    }
}
