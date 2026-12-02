//! The "Free up space" items: what each one is, how it is cleaned, and the
//! fixed command lines the privileged ones run through `pkexec`. Pure: the
//! scan (`super::scan`) fills in the sizes.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemId {
    PacmanCache,
    PacmanUninstalled,
    AurCache,
    Orphans,
    Journal,
    Trash,
    Thumbnails,
    Coredumps,
    Cargo,
    Npm,
    Pnpm,
    Pip,
    Go,
    Gradle,
}

impl ItemId {
    pub fn title(self) -> &'static str {
        match self {
            Self::PacmanCache => "Old package downloads",
            Self::PacmanUninstalled => "Downloads of removed packages",
            Self::AurCache => "AUR build files",
            Self::Orphans => "Unused dependencies",
            Self::Journal => "System journal",
            Self::Trash => "Trash",
            Self::Thumbnails => "Thumbnails",
            Self::Coredumps => "Crash dumps",
            Self::Cargo => "Cargo download cache",
            Self::Npm => "npm cache",
            Self::Pnpm => "pnpm store",
            Self::Pip => "pip cache",
            Self::Go => "Go build cache",
            Self::Gradle => "Gradle caches",
        }
    }

    pub fn explain(self) -> &'static str {
        match self {
            Self::PacmanCache => {
                "pacman keeps every package it downloads. Keeps the two newest versions of each (paccache -rk2) so a downgrade stays possible."
            }
            Self::PacmanUninstalled => {
                "Cached packages of software that is no longer installed (paccache -ruk0)."
            }
            Self::AurCache => {
                "Sources and builds yay / paru keep after installing AUR packages. They are fetched again when needed."
            }
            Self::Orphans => {
                "Packages installed as dependencies that nothing needs any more (pacman -Qdt). Review the list before removing."
            }
            Self::Journal => {
                "systemd's log. Vacuuming drops the oldest entries down to the size set in Settings."
            }
            Self::Trash => "Files you deleted in a file manager. Emptying cannot be undone.",
            Self::Thumbnails => "Preview images file managers made; they are recreated on demand.",
            Self::Coredumps => {
                "Memory dumps of crashed programs (systemd-coredump), only useful for debugging."
            }
            Self::Cargo => {
                "Downloaded crate archives (~/.cargo/registry/cache); re-downloaded when needed."
            }
            Self::Npm => "npm's package cache (~/.npm/_cacache).",
            Self::Pnpm => "pnpm's content store; projects re-fetch what they use.",
            Self::Pip => "pip's download and wheel cache.",
            Self::Go => "Go's build cache (GOCACHE); rebuilt as needed.",
            Self::Gradle => "Gradle's dependency and build caches (~/.gradle/caches).",
        }
    }
}

/// How an item is cleaned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CleanPlan {
    /// Delete everything inside these user-owned directories (the
    /// directories themselves stay; symlinks are removed, never followed).
    ClearDirs(Vec<PathBuf>),
    /// Run this fixed argv as root through `pkexec` (asks for a password).
    Root(Vec<String>),
}

impl CleanPlan {
    /// One line for the confirmation: what exactly will happen.
    pub fn describe(&self, home: &Path) -> String {
        match self {
            Self::ClearDirs(dirs) => {
                let list: Vec<String> = dirs.iter().map(|d| tilde(d, home)).collect();
                format!("Deletes everything inside {}", list.join(", "))
            }
            Self::Root(argv) => format!("Runs as root: pkexec {}", argv.join(" ")),
        }
    }
}

/// `~/x` for paths under `home`.
pub fn tilde(p: &Path, home: &Path) -> String {
    match p.strip_prefix(home) {
        Ok(rest) if !home.as_os_str().is_empty() => format!("~/{}", rest.display()),
        _ => p.display().to_string(),
    }
}

pub fn paccache_argv(uninstalled: bool) -> Vec<String> {
    let flags = if uninstalled { "-ruk0" } else { "-rk2" };
    vec!["paccache".into(), flags.into()]
}

/// Same selection as [`paccache_argv`], dry run (`-d`), for the size.
pub fn paccache_dry_argv(uninstalled: bool) -> Vec<String> {
    let flags = if uninstalled { "-duk0" } else { "-dk2" };
    vec!["paccache".into(), flags.into()]
}

/// A package name pacman could have printed: no option-looking or
/// shell-looking names reach the root command line.
pub fn valid_pkg_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "@._+-".contains(c))
}

/// `pacman -Rns --noconfirm -- <pkgs>`; `None` when the list is empty or a
/// name looks wrong.
pub fn orphans_argv(pkgs: &[String]) -> Option<Vec<String>> {
    if pkgs.is_empty() || !pkgs.iter().all(|p| valid_pkg_name(p)) {
        return None;
    }
    let mut argv: Vec<String> = ["pacman", "-Rns", "--noconfirm", "--"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    argv.extend(pkgs.iter().cloned());
    Some(argv)
}

pub fn journal_vacuum_argv(mb: u32) -> Vec<String> {
    vec![
        "journalctl".into(),
        format!("--vacuum-size={}M", mb.max(16)),
    ]
}

pub const COREDUMP_DIR: &str = "/var/lib/systemd/coredump";

/// Delete the `core.*` files directly in the coredump directory: `find`
/// never follows symlinks by default, and `-maxdepth 1 -type f` keeps it
/// to plain files in that one directory.
pub fn coredump_argv() -> Vec<String> {
    [
        "find",
        COREDUMP_DIR,
        "-mindepth",
        "1",
        "-maxdepth",
        "1",
        "-type",
        "f",
        "-name",
        "core.*",
        "-delete",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

/// Where each user cache lives.
pub struct Dirs {
    pub home: PathBuf,
    pub cache: PathBuf,
    pub data: PathBuf,
    pub cargo_home: PathBuf,
    pub go_cache: PathBuf,
}

impl Dirs {
    pub fn user_dirs(&self, id: ItemId) -> Vec<PathBuf> {
        let h = &self.home;
        match id {
            ItemId::AurCache => vec![self.cache.join("yay"), self.cache.join("paru")],
            ItemId::Trash => ["files", "info", "expunged"]
                .iter()
                .map(|d| self.data.join("Trash").join(d))
                .collect(),
            ItemId::Thumbnails => vec![self.cache.join("thumbnails")],
            ItemId::Cargo => vec![self.cargo_home.join("registry/cache")],
            ItemId::Npm => vec![h.join(".npm/_cacache")],
            ItemId::Pnpm => vec![self.data.join("pnpm/store"), self.cache.join("pnpm")],
            ItemId::Pip => vec![self.cache.join("pip")],
            ItemId::Go => vec![self.go_cache.clone()],
            ItemId::Gradle => vec![h.join(".gradle/caches")],
            _ => Vec::new(),
        }
    }
}

/// Items cleaned by emptying user directories, in menu order.
pub const USER_ITEMS: [ItemId; 9] = [
    ItemId::Trash,
    ItemId::Thumbnails,
    ItemId::AurCache,
    ItemId::Cargo,
    ItemId::Npm,
    ItemId::Pnpm,
    ItemId::Pip,
    ItemId::Go,
    ItemId::Gradle,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_command_lines_are_fixed() {
        assert_eq!(paccache_argv(false), ["paccache", "-rk2"]);
        assert_eq!(paccache_argv(true), ["paccache", "-ruk0"]);
        assert_eq!(paccache_dry_argv(false), ["paccache", "-dk2"]);
        assert_eq!(paccache_dry_argv(true), ["paccache", "-duk0"]);
        assert_eq!(
            journal_vacuum_argv(200),
            ["journalctl", "--vacuum-size=200M"]
        );
        assert_eq!(journal_vacuum_argv(0), ["journalctl", "--vacuum-size=16M"]);
        let core = coredump_argv();
        assert_eq!(core[0], "find");
        assert_eq!(core[1], COREDUMP_DIR);
        assert!(core.contains(&"-maxdepth".to_string()) && core.ends_with(&["-delete".into()]));
    }

    #[test]
    fn orphan_removal_rejects_odd_names() {
        let ok = vec!["lib32-foo".to_string(), "python-a.b+c".to_string()];
        assert_eq!(
            orphans_argv(&ok).unwrap(),
            [
                "pacman",
                "-Rns",
                "--noconfirm",
                "--",
                "lib32-foo",
                "python-a.b+c"
            ]
        );
        assert_eq!(orphans_argv(&[]), None);
        assert_eq!(orphans_argv(&["--root=/".to_string()]), None);
        assert_eq!(orphans_argv(&["a;rm -rf".to_string()]), None);
        assert_eq!(orphans_argv(&["a b".to_string()]), None);
    }

    #[test]
    fn plans_describe_themselves() {
        let home = Path::new("/home/u");
        let p = CleanPlan::ClearDirs(vec![home.join(".cache/yay"), home.join(".cache/paru")]);
        assert_eq!(
            p.describe(home),
            "Deletes everything inside ~/.cache/yay, ~/.cache/paru"
        );
        let r = CleanPlan::Root(paccache_argv(false));
        assert_eq!(r.describe(home), "Runs as root: pkexec paccache -rk2");
        assert_eq!(tilde(Path::new("/var/x"), home), "/var/x");
    }

    #[test]
    fn user_dirs_follow_xdg() {
        let d = Dirs {
            home: "/h".into(),
            cache: "/h/.cache".into(),
            data: "/h/.local/share".into(),
            cargo_home: "/h/.cargo".into(),
            go_cache: "/h/.cache/go-build".into(),
        };
        assert_eq!(
            d.user_dirs(ItemId::Trash),
            [
                PathBuf::from("/h/.local/share/Trash/files"),
                "/h/.local/share/Trash/info".into(),
                "/h/.local/share/Trash/expunged".into()
            ]
        );
        assert_eq!(
            d.user_dirs(ItemId::Cargo),
            [PathBuf::from("/h/.cargo/registry/cache")]
        );
        assert!(d.user_dirs(ItemId::Journal).is_empty());
    }
}
