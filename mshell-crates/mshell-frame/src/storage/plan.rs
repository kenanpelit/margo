//! Storage menu logic with no I/O: mount filtering, size parsing for
//! `journalctl` / `paccache` / `pacman -Qi` output, byte formatting,
//! thresholds with re-arm, and the path-safety checks the cleaners use.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

pub const GIB: u64 = 1024 * 1024 * 1024;

/// One line of `/proc/self/mounts`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountEntry {
    pub device: String,
    pub mount: String,
    pub fstype: String,
}

/// `\040`-style octal escapes in `/proc/self/mounts` fields.
fn unescape(field: &str) -> String {
    let b = field.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\'
            && i + 3 < b.len()
            && b[i + 1..i + 4].iter().all(|c| (b'0'..=b'7').contains(c))
        {
            let v = (b[i + 1] - b'0') * 64 + (b[i + 2] - b'0') * 8 + (b[i + 3] - b'0');
            out.push(v);
            i += 4;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn parse_mounts(text: &str) -> Vec<MountEntry> {
    text.lines()
        .filter_map(|l| {
            let mut f = l.split_whitespace();
            let device = unescape(f.next()?);
            let mount = unescape(f.next()?);
            let fstype = f.next()?.to_string();
            Some(MountEntry {
                device,
                mount,
                fstype,
            })
        })
        .collect()
}

/// Filesystem types that hold user data. Everything else (tmpfs, overlay,
/// squashfs, proc, cgroup, fuse portals, …) is left out of the overview.
const REAL_FS: &[&str] = &[
    "ext2", "ext3", "ext4", "btrfs", "xfs", "f2fs", "vfat", "exfat", "ntfs", "ntfs3", "fuseblk",
    "zfs", "bcachefs", "jfs", "reiserfs", "nilfs2", "hfsplus",
];

pub fn is_real_fs(e: &MountEntry) -> bool {
    REAL_FS.contains(&e.fstype.as_str())
        && !e.mount.starts_with("/proc")
        && !e.mount.starts_with("/sys")
        && !e.mount.starts_with("/run/user/")
        && !e.mount.contains("/.snapshots")
}

/// A filesystem for the overview: the shortest mount point of each device
/// (btrfs subvolumes of one device share their space), plus the others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filesystem {
    pub device: String,
    pub mount: String,
    pub fstype: String,
    pub also: Vec<String>,
}

pub fn filesystems(entries: &[MountEntry]) -> Vec<Filesystem> {
    let mut out: Vec<Filesystem> = Vec::new();
    for e in entries.iter().filter(|e| is_real_fs(e)) {
        if let Some(fs) = out.iter_mut().find(|f| f.device == e.device) {
            if e.mount.len() < fs.mount.len() {
                let old = std::mem::replace(&mut fs.mount, e.mount.clone());
                fs.also.push(old);
            } else if e.mount != fs.mount && !fs.also.contains(&e.mount) {
                fs.also.push(e.mount.clone());
            }
            fs.also.sort();
            continue;
        }
        out.push(Filesystem {
            device: e.device.clone(),
            mount: e.mount.clone(),
            fstype: e.fstype.clone(),
            also: Vec::new(),
        });
    }
    out.sort_by(|a, b| a.mount.cmp(&b.mount));
    out
}

/// `1.2G`, `512.0M`, `1.20 GiB`, `800 B`, `12 KiB` → bytes (binary units).
pub fn parse_size(s: &str) -> Option<u64> {
    let s = s.trim();
    let split = s
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(s.len());
    let (num, unit) = s.split_at(split);
    let n: f64 = num.parse().ok()?;
    let unit = unit.trim().trim_end_matches("iB").trim_end_matches('B');
    let mult = match unit.to_ascii_uppercase().as_str() {
        "" => 1u64,
        "K" => 1 << 10,
        "M" => 1 << 20,
        "G" => 1 << 30,
        "T" => 1 << 40,
        "P" => 1 << 50,
        _ => return None,
    };
    Some((n * mult as f64).round() as u64)
}

/// `journalctl --disk-usage`: "Archived and active journals take up 1.2G
/// in the file system."
pub fn parse_journal_usage(out: &str) -> Option<u64> {
    let rest = out.split("take up ").nth(1)?;
    parse_size(rest.split_whitespace().next()?)
}

/// `paccache -d…` (dry run): "==> finished dry run: 12 candidates (disk
/// space saved: 1.20 GiB)" → (12, bytes); "no candidate packages found" →
/// (0, 0).
pub fn parse_paccache(out: &str) -> Option<(u32, u64)> {
    if out.contains("no candidate packages found") {
        return Some((0, 0));
    }
    let line = out.lines().find(|l| l.contains("finished dry run"))?;
    let count: u32 = line
        .split(':')
        .nth(1)?
        .split_whitespace()
        .next()?
        .parse()
        .ok()?;
    let saved = line.split("saved:").nth(1)?.trim().trim_end_matches(')');
    Some((count, parse_size(saved)?))
}

/// Sum of the "Installed Size" lines of `pacman -Qi <pkgs…>`.
pub fn parse_installed_sizes(out: &str) -> u64 {
    out.lines()
        .filter(|l| l.starts_with("Installed Size"))
        .filter_map(|l| l.split_once(':'))
        .filter_map(|(_, v)| parse_size(v))
        .sum()
}

/// `1.2 GiB`, `340 MiB`, `0 B`.
pub fn format_bytes(b: u64) -> String {
    const UNITS: [&str; 5] = ["KiB", "MiB", "GiB", "TiB", "PiB"];
    if b < 1024 {
        return format!("{b} B");
    }
    let mut v = b as f64 / 1024.0;
    let mut i = 0;
    while v >= 1024.0 && i < UNITS.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if v >= 100.0 {
        format!("{v:.0} {}", UNITS[i])
    } else {
        format!("{v:.1} {}", UNITS[i])
    }
}

/// Free space as a percent of the total.
pub fn free_percent(avail: u64, total: u64) -> f64 {
    if total == 0 {
        return 100.0;
    }
    avail as f64 * 100.0 / total as f64
}

/// How a free-space reading is tinted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Ok,
    Warn,
    Danger,
}

pub fn level(avail: u64, total: u64, warn_percent: u32, danger_percent: u32) -> Level {
    let p = free_percent(avail, total);
    if p < f64::from(danger_percent) {
        Level::Danger
    } else if p < f64::from(warn_percent) {
        Level::Warn
    } else {
        Level::Ok
    }
}

/// Low-space rule: below `percent` % free and/or below `gb` GiB free (0
/// turns a side off).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Threshold {
    pub percent: u32,
    pub gb: u32,
}

impl Threshold {
    pub fn is_low(self, avail: u64, total: u64) -> bool {
        let by_pct = self.percent > 0 && free_percent(avail, total) < f64::from(self.percent);
        let by_gb = self.gb > 0 && avail < u64::from(self.gb) * GIB;
        by_pct || by_gb
    }

    /// Back above the line with a margin (2 points / 1 GiB), so a disk
    /// hovering at the threshold does not notify on every check.
    pub fn is_recovered(self, avail: u64, total: u64) -> bool {
        let margin = Threshold {
            percent: if self.percent > 0 {
                self.percent + 2
            } else {
                0
            },
            gb: if self.gb > 0 { self.gb + 1 } else { 0 },
        };
        !margin.is_low(avail, total)
    }
}

/// Which watched mounts have already been warned about.
#[derive(Debug, Default)]
pub struct LowSpaceTracker {
    warned: BTreeSet<String>,
}

impl LowSpaceTracker {
    /// Feed one reading; true when a notification is due now (first time
    /// low since the last recovery).
    pub fn check(&mut self, mount: &str, avail: u64, total: u64, th: Threshold) -> bool {
        if self.warned.contains(mount) {
            if th.is_recovered(avail, total) {
                self.warned.remove(mount);
            }
            return false;
        }
        if th.is_low(avail, total) {
            self.warned.insert(mount.to_string());
            return true;
        }
        false
    }
}

/// A directory the cleaners may empty: absolute, no `..`, strictly inside
/// `home` (never `home` itself). The caller also refuses a root that is a
/// symlink.
pub fn safe_clean_root(root: &Path, home: &Path) -> bool {
    root.is_absolute()
        && !root.components().any(|c| matches!(c, Component::ParentDir))
        && root != home
        && root.starts_with(home)
        && home.components().count() >= 2
}

/// The path of a direct child `name` of `root`, or `None` when the name
/// would leave it (`..`, a slash, empty).
pub fn child_of(root: &Path, name: &str) -> Option<PathBuf> {
    let ok = !name.is_empty() && name != "." && name != ".." && !name.contains('/');
    ok.then(|| root.join(name))
}

/// The `n` largest entries, biggest first.
pub fn largest(mut entries: Vec<(String, u64)>, n: usize) -> Vec<(String, u64)> {
    entries.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    entries.truncate(n);
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOUNTS: &str = "\
/dev/nvme0n1p2 / btrfs rw,relatime,subvol=/@ 0 0
proc /proc proc rw 0 0
tmpfs /tmp tmpfs rw 0 0
/dev/nvme0n1p2 /home btrfs rw,subvol=/@home 0 0
/dev/nvme0n1p1 /boot vfat rw 0 0
overlay /var/lib/docker/overlay2/x/merged overlay rw 0 0
/dev/loop0 /var/lib/snapd/snap/core/1 squashfs ro 0 0
/dev/sdb1 /run/media/kenan/My\\040Disk exfat rw 0 0
portal /run/user/1000/doc fuse.portal rw 0 0
/dev/nvme0n1p2 /.snapshots btrfs rw 0 0
";

    #[test]
    fn real_filesystems_only_one_row_per_device() {
        let fs = filesystems(&parse_mounts(MOUNTS));
        let mounts: Vec<&str> = fs.iter().map(|f| f.mount.as_str()).collect();
        assert_eq!(mounts, ["/", "/boot", "/run/media/kenan/My Disk"]);
        assert_eq!(fs[0].also, ["/home"]);
        assert_eq!(fs[2].fstype, "exfat");
    }

    #[test]
    fn shorter_mount_point_wins_whatever_the_order() {
        let fs = filesystems(&parse_mounts(
            "/dev/a /home btrfs rw 0 0\n/dev/a / btrfs rw 0 0\n",
        ));
        assert_eq!(fs.len(), 1);
        assert_eq!(fs[0].mount, "/");
        assert_eq!(fs[0].also, ["/home"]);
    }

    #[test]
    fn sizes_parse_in_every_spelling() {
        assert_eq!(parse_size("1.5G"), Some(3 * GIB / 2));
        assert_eq!(parse_size("1.50 GiB"), Some(3 * GIB / 2));
        assert_eq!(parse_size("512.0M"), Some(512 << 20));
        assert_eq!(parse_size("12 KiB"), Some(12 << 10));
        assert_eq!(parse_size("800 B"), Some(800));
        assert_eq!(parse_size("800B"), Some(800));
        assert_eq!(parse_size("0"), Some(0));
        assert_eq!(parse_size("lots"), None);
        assert_eq!(parse_size("3 XB"), None);
    }

    #[test]
    fn journal_usage_line() {
        let out = "Archived and active journals take up 1.2G in the file system.\n";
        assert_eq!(parse_journal_usage(out), parse_size("1.2G"));
        assert_eq!(
            parse_journal_usage("Journals take up 64.0M on disk."),
            Some(64 << 20)
        );
        assert_eq!(parse_journal_usage("No journal files were found."), None);
    }

    #[test]
    fn paccache_dry_run_summary() {
        let out = "==> candidate packages:\n/var/cache/pacman/pkg/a-1-x86_64.pkg.tar.zst\n\
                   ==> finished dry run: 12 candidates (disk space saved: 1.20 GiB)\n";
        let (n, b) = parse_paccache(out).unwrap();
        assert_eq!(n, 12);
        assert_eq!(b, parse_size("1.20 GiB").unwrap());
        assert_eq!(
            parse_paccache("==> no candidate packages found for pruning\n"),
            Some((0, 0))
        );
        assert_eq!(parse_paccache("error: something"), None);
    }

    #[test]
    fn installed_sizes_are_summed() {
        let out = "Name            : a\nInstalled Size  : 1.00 MiB\n\nName : b\nInstalled Size  : 512.00 KiB\n";
        assert_eq!(parse_installed_sizes(out), (1 << 20) + (512 << 10));
        assert_eq!(parse_installed_sizes(""), 0);
    }

    #[test]
    fn bytes_read_well() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1023), "1023 B");
        assert_eq!(format_bytes(1536), "1.5 KiB");
        assert_eq!(format_bytes(3 * GIB / 2), "1.5 GiB");
        assert_eq!(format_bytes(250 * GIB), "250 GiB");
    }

    #[test]
    fn tint_levels() {
        assert_eq!(level(50, 100, 20, 10), Level::Ok);
        assert_eq!(level(15, 100, 20, 10), Level::Warn);
        assert_eq!(level(5, 100, 20, 10), Level::Danger);
        assert_eq!(level(0, 0, 20, 10), Level::Ok);
    }

    #[test]
    fn threshold_by_percent_or_gb() {
        let t = Threshold { percent: 10, gb: 0 };
        assert!(t.is_low(9, 100));
        assert!(!t.is_low(10, 100));
        let t = Threshold { percent: 0, gb: 5 };
        assert!(t.is_low(4 * GIB, 1000 * GIB));
        assert!(!t.is_low(6 * GIB, 1000 * GIB));
        let off = Threshold { percent: 0, gb: 0 };
        assert!(!off.is_low(0, 100));
    }

    #[test]
    fn warns_once_then_rearms_after_recovery() {
        let th = Threshold { percent: 10, gb: 0 };
        let mut t = LowSpaceTracker::default();
        assert!(!t.check("/", 50, 100, th), "plenty of space");
        assert!(t.check("/", 8, 100, th), "first time low");
        assert!(!t.check("/", 7, 100, th), "still low: no repeat");
        assert!(!t.check("/", 11, 100, th), "barely above: not re-armed");
        assert!(!t.check("/", 9, 100, th), "so no repeat either");
        assert!(
            !t.check("/", 13, 100, th),
            "recovered with margin: re-armed"
        );
        assert!(t.check("/", 9, 100, th), "low again → notify again");
        assert!(t.check("/home", 1, 100, th), "mounts are tracked apart");
    }

    #[test]
    fn clean_roots_stay_inside_home() {
        let home = Path::new("/home/u");
        assert!(safe_clean_root(Path::new("/home/u/.cache/yay"), home));
        assert!(!safe_clean_root(home, home));
        assert!(!safe_clean_root(Path::new("/home/u/../etc"), home));
        assert!(!safe_clean_root(Path::new("/etc"), home));
        assert!(!safe_clean_root(Path::new("relative"), home));
        assert!(!safe_clean_root(Path::new("/x"), Path::new("/")));
    }

    #[test]
    fn children_cannot_escape() {
        let root = Path::new("/home/u/.cache");
        assert_eq!(child_of(root, "pip"), Some(root.join("pip")));
        assert_eq!(child_of(root, ".."), None);
        assert_eq!(child_of(root, "a/b"), None);
        assert_eq!(child_of(root, ""), None);
    }

    #[test]
    fn largest_keeps_the_top_n() {
        let v = vec![("a".into(), 5), ("b".into(), 50), ("c".into(), 7)];
        let top = largest(v, 2);
        assert_eq!(top, [("b".to_string(), 50), ("c".to_string(), 7)]);
    }
}
