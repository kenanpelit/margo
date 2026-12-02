//! Storage I/O off the GTK thread: `statvfs`, size walks with a deadline,
//! external tools with a timeout, and the cleaners. Everything here runs on
//! the storage worker thread (nice 19).

use super::items::{self, CleanPlan, Dirs, ItemId};
use super::plan;
use std::io::Read;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// `(total, available)` bytes of the filesystem holding `path`.
pub fn statvfs(path: &str) -> Option<(u64, u64)> {
    use std::ffi::CString;
    use std::mem::MaybeUninit;
    let c = CString::new(path).ok()?;
    let mut st: MaybeUninit<libc::statvfs64> = MaybeUninit::uninit();
    // SAFETY: `c` is a valid NUL-terminated path and `st` a writable
    // statvfs64 buffer; the struct is read only after a 0 return.
    let rc = unsafe { libc::statvfs64(c.as_ptr(), st.as_mut_ptr()) };
    if rc != 0 {
        return None;
    }
    // SAFETY: statvfs64 returned 0, so it filled the buffer.
    let s = unsafe { st.assume_init() };
    let bs = s.f_frsize;
    Some((s.f_blocks * bs, s.f_bavail * bs))
}

/// Lower this thread's CPU priority (children inherit it).
pub fn lower_priority() {
    // SAFETY: plain syscalls on the calling thread's own id.
    unsafe {
        let tid = libc::gettid();
        libc::setpriority(libc::PRIO_PROCESS, tid as libc::id_t, 19);
    }
}

/// Disk usage of `root` (allocated blocks), not following symlinks and
/// staying on its filesystem. `false` = cut short by the deadline.
pub fn dir_size(root: &Path, deadline: Instant) -> (u64, bool) {
    let Ok(meta) = std::fs::symlink_metadata(root) else {
        return (0, true);
    };
    if !meta.is_dir() {
        return (meta.blocks() * 512, true);
    }
    let dev = meta.dev();
    let mut total = meta.blocks() * 512;
    let mut stack = vec![root.to_path_buf()];
    let mut n = 0u32;
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in rd.flatten() {
            n = n.wrapping_add(1);
            if n.is_multiple_of(512) && Instant::now() > deadline {
                return (total, false);
            }
            let Ok(m) = e.metadata() else { continue };
            total += m.blocks() * 512;
            if m.is_dir() && m.dev() == dev {
                stack.push(e.path());
            }
        }
    }
    (total, true)
}

/// Run `argv` with `LC_ALL=C`, stdout captured; `None` on spawn failure or
/// timeout (the child is killed).
pub fn run_capture(argv: &[String], timeout: Duration) -> Option<(bool, String)> {
    let (prog, args) = argv.split_first()?;
    let mut child = Command::new(prog)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut out = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = out.read_to_string(&mut s);
        s
    });
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    };
    Some((status.success(), reader.join().unwrap_or_default()))
}

/// One measured cleanup item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemRow {
    pub id: ItemId,
    pub size: u64,
    /// The size walk ran out of time: at least `size`.
    pub partial: bool,
    /// Extra line ("12 packages", "2 versions kept").
    pub detail: Option<String>,
    /// How it is cleaned; `None` = shown with `note` only.
    pub plan: Option<CleanPlan>,
    /// Why it cannot be cleaned here (missing tool).
    pub note: Option<String>,
    /// Package names (unused dependencies only).
    pub packages: Vec<String>,
}

impl ItemRow {
    fn new(id: ItemId, size: u64) -> Self {
        Self {
            id,
            size,
            partial: false,
            detail: None,
            plan: None,
            note: None,
            packages: Vec::new(),
        }
    }
}

const TOOL_TIMEOUT: Duration = Duration::from_secs(20);

fn on_path(tool: &str) -> bool {
    margo_fs::path::on_path(tool)
}

/// Measure every item. Items with nothing to free are left out.
pub fn measure(dirs: &Dirs, journal_mb: u32, deadline: Instant) -> Vec<ItemRow> {
    let mut rows = Vec::new();
    let pkexec = on_path("pkexec");
    let need_pkexec = "pkexec (polkit) is needed to clean this".to_string();

    if on_path("pacman") {
        let pkg_dir = Path::new("/var/cache/pacman/pkg");
        if on_path("paccache") {
            for (id, uninstalled) in [
                (ItemId::PacmanCache, false),
                (ItemId::PacmanUninstalled, true),
            ] {
                let out = run_capture(&items::paccache_dry_argv(uninstalled), TOOL_TIMEOUT);
                if let Some((n, bytes)) = out.and_then(|(_, o)| plan::parse_paccache(&o))
                    && n > 0
                {
                    let mut r = ItemRow::new(id, bytes);
                    r.detail = Some(format!("{n} package files"));
                    if pkexec {
                        r.plan = Some(CleanPlan::Root(items::paccache_argv(uninstalled)));
                    } else {
                        r.note = Some(need_pkexec.clone());
                    }
                    rows.push(r);
                }
            }
        } else {
            let (size, done) = dir_size(pkg_dir, deadline);
            if size > 0 {
                let mut r = ItemRow::new(ItemId::PacmanCache, size);
                r.partial = !done;
                r.detail = Some("whole package cache".into());
                r.note = Some("Install pacman-contrib for paccache to clean it safely".into());
                rows.push(r);
            }
        }

        let orphans = run_capture(&["pacman".to_string(), "-Qdtq".to_string()], TOOL_TIMEOUT)
            .map(|(_, o)| {
                o.lines()
                    .map(str::trim)
                    .filter(|l| items::valid_pkg_name(l))
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if !orphans.is_empty() {
            let mut argv = vec!["pacman".to_string(), "-Qi".to_string()];
            argv.extend(orphans.iter().cloned());
            let size = run_capture(&argv, TOOL_TIMEOUT)
                .map(|(_, o)| plan::parse_installed_sizes(&o))
                .unwrap_or(0);
            let mut r = ItemRow::new(ItemId::Orphans, size);
            r.detail = Some(format!("{} packages", orphans.len()));
            match (pkexec, items::orphans_argv(&orphans)) {
                (true, Some(argv)) => r.plan = Some(CleanPlan::Root(argv)),
                (false, _) => r.note = Some(need_pkexec.clone()),
                (true, None) => r.note = Some("Unexpected package names; not offered".into()),
            }
            r.packages = orphans;
            rows.push(r);
        }
    }

    if on_path("journalctl")
        && let Some((_, out)) = run_capture(
            &["journalctl".to_string(), "--disk-usage".to_string()],
            TOOL_TIMEOUT,
        )
        && let Some(size) = plan::parse_journal_usage(&out)
    {
        let mut r = ItemRow::new(ItemId::Journal, size);
        r.detail = Some(format!("vacuum to {} MiB", journal_mb.max(16)));
        if size > u64::from(journal_mb.max(16)) << 20 {
            if pkexec {
                r.plan = Some(CleanPlan::Root(items::journal_vacuum_argv(journal_mb)));
            } else {
                r.note = Some(need_pkexec.clone());
            }
        } else {
            r.note = Some("Already at or under the vacuum size".into());
        }
        rows.push(r);
    }

    let (core, done) = dir_size(Path::new(items::COREDUMP_DIR), deadline);
    // The directory itself has a block or two; only count real dumps.
    if core > 64 * 1024 {
        let mut r = ItemRow::new(ItemId::Coredumps, core);
        r.partial = !done;
        if pkexec && on_path("find") {
            r.plan = Some(CleanPlan::Root(items::coredump_argv()));
        } else {
            r.note = Some(need_pkexec);
        }
        rows.push(r);
    }

    for id in items::USER_ITEMS {
        let roots: Vec<PathBuf> = dirs
            .user_dirs(id)
            .into_iter()
            .filter(|d| is_plain_dir(d) && plan::safe_clean_root(d, &dirs.home))
            .collect();
        let mut size = 0;
        let mut complete = true;
        for d in &roots {
            let (s, done) = dir_size(d, deadline);
            // Don't count the (kept) directory itself.
            size += s.saturating_sub(4096);
            complete &= done;
        }
        if size >= 1 << 20 {
            let mut r = ItemRow::new(id, size);
            r.partial = !complete;
            r.plan = Some(CleanPlan::ClearDirs(roots));
            rows.push(r);
        }
    }
    rows.sort_by_key(|r| std::cmp::Reverse(r.size));
    rows
}

/// The `n` largest direct children of `root` (the user cache).
pub fn largest_children(root: &Path, n: usize, deadline: Instant) -> Vec<(String, u64)> {
    let Ok(rd) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let sizes: Vec<(String, u64)> = rd
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            Some((name, dir_size(&e.path(), deadline).0))
        })
        .collect();
    plan::largest(sizes, n)
}

/// A real directory (not a symlink to one).
fn is_plain_dir(p: &Path) -> bool {
    std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir())
}

/// Remove one entry: a symlink or file is unlinked (a link's target is
/// never touched), a directory removed recursively without following
/// symlinks inside it.
fn remove_entry(p: &Path) -> std::io::Result<()> {
    let m = std::fs::symlink_metadata(p)?;
    if m.is_dir() {
        std::fs::remove_dir_all(p)
    } else {
        std::fs::remove_file(p)
    }
}

/// Empty `root` (it must be a plain directory inside `home`); returns how
/// many entries could not be removed.
pub fn clear_dir(root: &Path, home: &Path) -> Result<usize, String> {
    if !plan::safe_clean_root(root, home) {
        return Err(format!("{} is outside your home folder", root.display()));
    }
    if !is_plain_dir(root) {
        return Err(format!("{} is not a plain folder", root.display()));
    }
    let rd = std::fs::read_dir(root).map_err(|e| e.to_string())?;
    let mut failed = 0;
    for e in rd.flatten() {
        let Some(name) = e.file_name().to_str().map(str::to_string) else {
            failed += 1;
            continue;
        };
        let Some(p) = plan::child_of(root, &name) else {
            failed += 1;
            continue;
        };
        if remove_entry(&p).is_err() {
            failed += 1;
        }
    }
    Ok(failed)
}

/// Delete one direct child `name` of `root` (a top ~/.cache entry).
pub fn delete_child(root: &Path, name: &str, home: &Path) -> Result<(), String> {
    if !plan::safe_clean_root(root, home) || !is_plain_dir(root) {
        return Err(format!(
            "{} is not a plain folder in your home",
            root.display()
        ));
    }
    let p = plan::child_of(root, name).ok_or_else(|| format!("bad entry name {name:?}"))?;
    remove_entry(&p).map_err(|e| e.to_string())
}

/// Run a clean plan. Root plans block until pkexec returns.
pub fn run_plan(plan: &CleanPlan, home: &Path) -> Result<(), String> {
    match plan {
        CleanPlan::ClearDirs(dirs) => {
            let mut failed = 0;
            for d in dirs {
                failed += clear_dir(d, home)?;
            }
            if failed > 0 {
                Err(format!("{failed} entries could not be removed"))
            } else {
                Ok(())
            }
        }
        CleanPlan::Root(argv) => {
            let out = Command::new("pkexec")
                .args(argv)
                .env("LC_ALL", "C")
                .stdin(Stdio::null())
                .output()
                .map_err(|e| format!("pkexec: {e}"))?;
            if out.status.success() {
                Ok(())
            } else if out.status.code() == Some(126) || out.status.code() == Some(127) {
                Err("Not authorised (polkit prompt dismissed)".into())
            } else {
                let err = String::from_utf8_lossy(&out.stderr);
                let last = err.lines().last().unwrap_or("failed").trim().to_string();
                Err(last)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn clearing_never_follows_symlinks_out() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("home");
        let cache = home.join(".cache/yay");
        let outside = tmp.path().join("precious");
        std::fs::create_dir_all(cache.join("pkg/src")).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("keep.txt"), "x").unwrap();
        std::fs::write(cache.join("pkg/src/a.o"), "y").unwrap();
        symlink(&outside, cache.join("link-to-outside")).unwrap();
        symlink(&outside, cache.join("pkg/inner-link")).unwrap();

        assert_eq!(clear_dir(&cache, &home), Ok(0));
        assert!(cache.is_dir(), "the root stays");
        assert_eq!(std::fs::read_dir(&cache).unwrap().count(), 0);
        assert!(outside.join("keep.txt").exists(), "link targets untouched");
    }

    #[test]
    fn a_symlinked_root_or_one_outside_home_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("home");
        let outside = tmp.path().join("elsewhere");
        std::fs::create_dir_all(home.join(".cache")).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("keep"), "x").unwrap();
        symlink(&outside, home.join(".cache/pip")).unwrap();
        assert!(clear_dir(&home.join(".cache/pip"), &home).is_err());
        assert!(clear_dir(&outside, &home).is_err());
        assert!(outside.join("keep").exists());
    }

    #[test]
    fn deleting_a_cache_child_stays_in_the_root() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("home");
        let cache = home.join(".cache");
        let outside = tmp.path().join("keep");
        std::fs::create_dir_all(cache.join("big/sub")).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("f"), "x").unwrap();
        symlink(&outside, cache.join("ln")).unwrap();

        assert!(delete_child(&cache, "../keep", &home).is_err());
        assert!(delete_child(&cache, "..", &home).is_err());
        assert_eq!(delete_child(&cache, "ln", &home), Ok(()));
        assert!(outside.join("f").exists(), "only the link went");
        assert_eq!(delete_child(&cache, "big", &home), Ok(()));
        assert!(!cache.join("big").exists());
    }

    #[test]
    fn sizes_add_up_and_skip_link_targets() {
        let tmp = tempfile::tempdir().unwrap();
        let d = tmp.path().join("d");
        std::fs::create_dir_all(d.join("x")).unwrap();
        std::fs::write(d.join("x/f"), vec![1u8; 64 * 1024]).unwrap();
        let big = tmp.path().join("big");
        std::fs::write(&big, vec![1u8; 1 << 20]).unwrap();
        symlink(&big, d.join("ln")).unwrap();
        let (s, done) = dir_size(&d, Instant::now() + Duration::from_secs(10));
        assert!(done);
        assert!((64 * 1024..(1 << 20)).contains(&s), "{s}");
        assert_eq!(
            dir_size(&tmp.path().join("none"), Instant::now()),
            (0, true)
        );
    }

    #[test]
    fn largest_children_lists_by_size() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join("a")).unwrap();
        std::fs::write(tmp.path().join("a/f"), vec![1u8; 200 * 1024]).unwrap();
        std::fs::write(tmp.path().join("b"), vec![1u8; 8 * 1024]).unwrap();
        let top = largest_children(tmp.path(), 1, Instant::now() + Duration::from_secs(5));
        assert_eq!(top.len(), 1);
        assert_eq!(top[0].0, "a");
    }

    #[test]
    fn tool_runs_time_out() {
        let r = run_capture(
            &["sleep".to_string(), "5".to_string()],
            Duration::from_millis(200),
        );
        assert_eq!(r, None);
        let r = run_capture(&["true".to_string()], Duration::from_secs(5));
        assert_eq!(r, Some((true, String::new())));
        assert_eq!(
            run_capture(&["/nonexistent-tool".to_string()], Duration::from_secs(1)),
            None
        );
    }
}
