//! A still frame of a video wallpaper for the shell's own wallpaper, so the
//! matugen theme colours, the lock screen and the greeter sync follow the
//! video (the video plays on its own layer surface; mshell would otherwise
//! keep theming from the previous image). Ports walleverything 1.0.1.
//!
//! One full-size frame per video file (at 1 s, or the first frame of a
//! shorter clip) is cut by `ffmpeg` into `$XDG_CACHE_HOME/mshell/video-stills/`
//! once and reused while the file is unchanged (path + size + mtime key).

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// `src` as a local video file, or `None` for a URL / missing file (a
/// stream has no cheap frame to cut).
pub fn local_file(src: &str) -> Option<PathBuf> {
    let src = src.trim();
    let path = match src.strip_prefix("file://") {
        Some(p) => PathBuf::from(p),
        None if src.contains("://") => return None,
        None => PathBuf::from(src),
    };
    let path = std::path::absolute(&path).ok()?;
    path.is_file().then_some(path)
}

/// FNV-1a: stable across Rust releases, unlike `DefaultHasher`, so the
/// cache key survives an upgrade.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// Where the still of `video` (with its `size` and `mtime`) is cached: the
/// file stem for a readable name, plus a hash of everything that changes
/// the frame.
pub fn still_path(dir: &Path, video: &Path, size: u64, mtime: u64) -> PathBuf {
    let stem: String = video
        .file_stem()
        .map(|s| s.to_string_lossy())
        .unwrap_or_default()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .take(48)
        .collect();
    let key = format!("{}\0{size}\0{mtime}", video.display());
    dir.join(format!("{stem}-{:016x}.jpg", fnv1a(key.as_bytes())))
}

/// `ffmpeg` arguments cutting one frame of `video` into `out`, `seek`
/// seconds in (`None`: the first frame).
pub fn ffmpeg_args(video: &Path, out: &Path, seek: Option<u32>) -> Vec<String> {
    let mut args: Vec<String> = ["-v", "error", "-nostdin", "-y"].map(String::from).to_vec();
    if let Some(s) = seek {
        args.extend(["-ss".to_string(), s.to_string()]);
    }
    args.extend([
        "-i".to_string(),
        video.display().to_string(),
        "-frames:v".to_string(),
        "1".to_string(),
        "-q:v".to_string(),
        "2".to_string(),
        out.display().to_string(),
    ]);
    args
}

fn cut(video: &Path, out: &Path, seek: Option<u32>) -> bool {
    Command::new("ffmpeg")
        .args(ffmpeg_args(video, out, seek))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
        && std::fs::metadata(out).is_ok_and(|m| m.len() > 0)
}

/// The cached still of `video`, cut now when missing. Written to a
/// `.part.jpg` first so a half-written frame is never taken as cached.
/// `Err` says why there is none (no ffmpeg, unreadable video).
pub fn still_for(video: &Path) -> Result<PathBuf, String> {
    use std::os::unix::fs::MetadataExt;
    let meta = std::fs::metadata(video).map_err(|e| format!("{}: {e}", video.display()))?;
    let dir = margo_fs::xdg::cache_home().join("mshell/video-stills");
    let still = still_path(&dir, video, meta.len(), meta.mtime().max(0) as u64);
    if still.is_file() {
        return Ok(still);
    }
    if !margo_fs::path::on_path("ffmpeg") {
        return Err("ffmpeg is not installed".into());
    }
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let part = still.with_extension("part.jpg");
    if !(cut(video, &part, Some(1)) || cut(video, &part, None)) {
        let _ = std::fs::remove_file(&part);
        return Err(format!(
            "ffmpeg could not read a frame of {}",
            video.display()
        ));
    }
    std::fs::rename(&part, &still).map_err(|e| format!("{}: {e}", still.display()))?;
    Ok(still)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_have_no_local_still() {
        assert_eq!(local_file("https://example.com/v.mp4"), None);
        assert_eq!(local_file("/definitely/not/here.mp4"), None);
        let exe = std::env::current_exe().unwrap();
        assert_eq!(local_file(&exe.display().to_string()), Some(exe.clone()));
        assert_eq!(local_file(&format!("file://{}", exe.display())), Some(exe));
    }

    #[test]
    fn the_cache_key_follows_the_file_contents() {
        let dir = Path::new("/c");
        let v = Path::new("/v/Ocean waves.mp4");
        let a = still_path(dir, v, 10, 100);
        assert_eq!(a, still_path(dir, v, 10, 100), "stable");
        assert_ne!(a, still_path(dir, v, 11, 100), "size changes it");
        assert_ne!(a, still_path(dir, v, 10, 101), "mtime changes it");
        let name = a.file_name().unwrap().to_string_lossy().to_string();
        assert!(name.starts_with("Ocean_waves-"), "{name}");
        assert!(name.ends_with(".jpg"), "{name}");
        assert_eq!(a.parent(), Some(dir));
    }

    #[test]
    fn ffmpeg_cuts_one_frame_with_an_optional_seek() {
        let (v, o) = (Path::new("/v.mp4"), Path::new("/o.jpg"));
        let with = ffmpeg_args(v, o, Some(1));
        assert_eq!(&with[4..6], ["-ss", "1"]);
        assert!(with.windows(2).any(|w| w == ["-frames:v", "1"]));
        assert_eq!(with.last().map(String::as_str), Some("/o.jpg"));
        assert!(!ffmpeg_args(v, o, None).contains(&"-ss".to_string()));
    }
}
