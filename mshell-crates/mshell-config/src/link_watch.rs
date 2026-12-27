//! Watch a directory whose files may be links into a dotfiles repo.
//!
//! inotify reports what happens in the watched directory. A profile that is a
//! link (`profiles/work.yaml -> ~/dotfiles/…/work.yaml`) changes in another one,
//! so an edit there, a `git pull`, a `sed -i` went unnoticed until the next
//! login. [`LinkWatch`] also watches the directories the links lead to, and
//! [`LinkWatch::follow`] reports a change of the file under the link's own path,
//! which is the one the callers know.
//!
//! The directories are watched and not the files: a save by rename replaces the
//! file, and a watch on the old one would be gone with it.

use notify::event::ModifyKind;
use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

pub struct LinkWatch {
    watcher: RecommendedWatcher,
    dir: PathBuf,
    /// Where a link leads, and the link.
    links: Vec<(PathBuf, PathBuf)>,
    /// The directories watched for `links`.
    target_dirs: HashSet<PathBuf>,
}

impl LinkWatch {
    /// Watch `dir` and what its links lead to; the events go to `tx`.
    pub fn new(dir: &Path, tx: Sender<notify::Result<Event>>) -> notify::Result<Self> {
        let mut watcher = RecommendedWatcher::new(tx, Config::default())?;
        watcher.watch(dir, RecursiveMode::NonRecursive)?;
        let mut this = Self {
            watcher,
            dir: dir.to_path_buf(),
            links: Vec::new(),
            target_dirs: HashSet::new(),
        };
        this.sync();
        Ok(this)
    }

    /// Pass every event through here. What comes out speaks of files in the
    /// watched directory only: a change behind a link is a change of the link,
    /// and what else happens next to the linked file is dropped (no paths). A
    /// link that was added or replaced is followed from now on.
    pub fn follow(&mut self, mut event: Event) -> Event {
        let renames = matches!(
            event.kind,
            EventKind::Create(_) | EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(_))
        );
        if renames && event.paths.iter().any(|p| self.is_own(p)) {
            self.sync();
        }
        let behind: Vec<PathBuf> = self
            .links
            .iter()
            .filter(|(target, _)| event.paths.contains(target))
            .map(|(_, link)| link.clone())
            .collect();
        event.paths.retain(|p| self.is_own(p));
        event.paths.extend(behind);
        event
    }

    fn is_own(&self, path: &Path) -> bool {
        path.parent() == Some(self.dir.as_path())
    }

    fn sync(&mut self) {
        self.links = fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| Some((link_target(&entry.path())?, entry.path())))
            .collect();

        let own = fs::canonicalize(&self.dir).ok();
        let dirs: HashSet<PathBuf> = self
            .links
            .iter()
            .filter_map(|(target, _)| target.parent().map(Path::to_path_buf))
            .filter(|dir| Some(dir) != own.as_ref())
            .collect();
        for stale in self.target_dirs.difference(&dirs) {
            let _ = self.watcher.unwatch(stale);
        }
        let mut watched = HashSet::new();
        for dir in dirs {
            if self.target_dirs.contains(&dir) {
                watched.insert(dir);
                continue;
            }
            match self.watcher.watch(&dir, RecursiveMode::NonRecursive) {
                Ok(()) => {
                    watched.insert(dir);
                }
                Err(e) => {
                    tracing::warn!(error = %e, dir = %dir.display(), "cannot watch the files behind the links; edits there need a reload")
                }
            }
        }
        self.target_dirs = watched;
    }
}

/// The file `path` leads to, `None` when it is no link. A link whose file is
/// gone for a moment (git replaces it) still has one: that is where it will
/// come back.
fn link_target(path: &Path) -> Option<PathBuf> {
    if !fs::symlink_metadata(path).ok()?.file_type().is_symlink() {
        return None;
    }
    if let Ok(target) = fs::canonicalize(path) {
        return Some(target);
    }
    let target = margo_fs::atomic_write::resolve_symlink_target(path);
    let dir = fs::canonicalize(target.parent()?).ok()?;
    Some(dir.join(target.file_name()?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;
    use std::sync::mpsc::{Receiver, channel};
    use std::time::{Duration, Instant};

    struct Setup {
        _tmp: tempfile::TempDir,
        root: PathBuf,
        link: PathBuf,
        watch: LinkWatch,
        rx: Receiver<notify::Result<Event>>,
    }

    /// `profiles/a.yaml -> <root>/mdots/a.yaml`, where `mdots` is itself a link
    /// to `repo`, as a dotfiles manager sets it up.
    fn setup() -> Setup {
        let tmp = tempfile::tempdir().unwrap();
        let root = fs::canonicalize(tmp.path()).unwrap();
        for dir in ["profiles", "repo", "other"] {
            fs::create_dir(root.join(dir)).unwrap();
        }
        symlink("repo", root.join("mdots")).unwrap();
        fs::write(root.join("repo/a.yaml"), "a: 1\n").unwrap();
        let link = root.join("profiles/a.yaml");
        symlink(root.join("mdots/a.yaml"), &link).unwrap();
        let (tx, rx) = channel();
        let watch = LinkWatch::new(&root.join("profiles"), tx).unwrap();
        Setup {
            _tmp: tmp,
            root,
            link,
            watch,
            rx,
        }
    }

    impl Setup {
        /// Whether a change of the link's file is reported within `wait`.
        fn sees_change(&mut self, wait: Duration) -> bool {
            let end = Instant::now() + wait;
            while let Some(left) = end.checked_duration_since(Instant::now()) {
                let Ok(Ok(event)) = self.rx.recv_timeout(left) else {
                    return false;
                };
                let event = self.watch.follow(event);
                if !matches!(event.kind, EventKind::Access(_)) && event.paths.contains(&self.link) {
                    // The rest of the same save.
                    while let Ok(Ok(more)) = self.rx.recv_timeout(Duration::from_millis(100)) {
                        self.watch.follow(more);
                    }
                    return true;
                }
            }
            false
        }
    }

    const SOON: Duration = Duration::from_secs(5);

    #[test]
    fn an_edit_behind_a_link_is_a_change_of_the_link() {
        let mut s = setup();
        let file = s.root.join("repo/a.yaml");
        fs::write(&file, "a: 2\n").unwrap();
        assert!(s.sees_change(SOON), "written in place");

        for body in ["a: 3\n", "a: 4\n"] {
            let tmp = s.root.join("repo/.a.new");
            fs::write(&tmp, body).unwrap();
            fs::rename(&tmp, &file).unwrap();
            assert!(s.sees_change(SOON), "saved by rename");
        }

        fs::write(s.root.join("repo/b.yaml"), "b: 1\n").unwrap();
        assert!(
            !s.sees_change(Duration::from_millis(300)),
            "a neighbour in the repo is not ours"
        );
    }

    #[test]
    fn a_link_that_leads_elsewhere_is_followed_there() {
        let mut s = setup();
        fs::write(s.root.join("other/a.yaml"), "a: 5\n").unwrap();
        fs::remove_file(&s.link).unwrap();
        symlink("../other/a.yaml", &s.link).unwrap();
        assert!(s.sees_change(SOON), "the link itself was replaced");

        fs::write(s.root.join("other/a.yaml"), "a: 6\n").unwrap();
        assert!(s.sees_change(SOON), "the new file is watched");
        fs::write(s.root.join("repo/a.yaml"), "a: 7\n").unwrap();
        assert!(
            !s.sees_change(Duration::from_millis(300)),
            "the old one is not"
        );
    }

    #[test]
    fn a_file_that_comes_back_is_noticed() {
        let mut s = setup();
        let file = s.root.join("repo/a.yaml");
        fs::remove_file(&file).unwrap();
        assert!(s.sees_change(SOON), "gone");
        // Something else makes the watch look at the links again meanwhile.
        fs::write(s.root.join("profiles/c.yaml"), "c: 1\n").unwrap();
        while let Ok(Ok(event)) = s.rx.recv_timeout(Duration::from_millis(200)) {
            s.watch.follow(event);
        }
        fs::write(&file, "a: 8\n").unwrap();
        assert!(s.sees_change(SOON), "back");
    }
}
