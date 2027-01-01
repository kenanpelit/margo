//! `mshellctl screenshot` — the single front door for screenshots.
//!
//! Drives the shell's own screenshot engine (the same one behind the GUI
//! `mshellctl menu screenshot`: in-shell selectors + save / clipboard /
//! editor / notify) headlessly over IPC. One engine, one tool — keybinds,
//! the CLI, and the menu all run the exact same path.
//!
//! ```text
//! mshellctl screenshot region|window|output|full|repeat [EDITOR] [--copy|--save|--edit] [--delay N]
//! mshellctl screenshot region|window|output|full|repeat --pin
//! mshellctl screenshot cancel
//! mshellctl screenshot ocr [--lang eng+tur] [--translate [--to LANG]]
//! mshellctl screenshot qr
//! mshellctl screenshot palette [-n 8]
//! mshellctl screenshot measure
//! ```
//! Default delivery is file + clipboard. `--copy` = clipboard only,
//! `--save` = file only, `--edit` = editor → save (no clipboard),
//! `--pin` = float the capture on screen (always on top, nothing saved).
//! `--no-notify` leaves out the notification at the end.
//! A positional editor name (`mshellctl screenshot region satty`) forces
//! that annotation tool and implies `--edit`.

use crate::bus::shell;
use clap::{Args, Subcommand};

#[derive(Subcommand, Debug)]
pub enum ScreenshotCommands {
    /// Region select (in-shell selector) → capture.
    Region(Capture),
    /// Focused window → capture.
    Window(Capture),
    /// Pick an output (monitor) → capture.
    Output(Capture),
    /// Whole layout (every output) → capture.
    Full(Capture),
    /// Re-capture the last selected region (no reselect). Falls back
    /// to a normal region select the first time it's used.
    Repeat(Capture),
    /// Call off a delayed capture that still waits (`--delay`, or the
    /// menu's delay). The Screenshot pill shows the seconds left.
    Cancel,
    /// Region select → OCR (tesseract) → copy the text. Runs the
    /// `mscreenshot ocr` pipeline, which uses the in-shell selector.
    Ocr {
        /// tesseract languages joined with `+` (default:
        /// $MSCREENSHOT_OCR_LANG, else eng+tur when installed).
        #[arg(long, short = 'l')]
        lang: Option<String>,
        /// Translate the text (Settings → Translate) and copy that instead.
        #[arg(long, short = 't')]
        translate: bool,
        /// Target language for `--translate` (e.g. `en`); implies it.
        #[arg(long, value_name = "LANG")]
        to: Option<String>,
    },
    /// Region select → measure: copy the size as `WxH` (device pixels)
    /// and notify position / aspect / output. Runs `mscreenshot measure`.
    Measure,
    /// Region select → decode QR codes / barcodes (zbarimg) → copy.
    Qr,
    /// Region select → dominant colours → copy the hex codes.
    Palette {
        /// Number of colours (1-16, default 8).
        #[arg(long, short = 'n')]
        count: Option<u8>,
    },
    /// (internal) Open the in-shell area selector and print the chosen
    /// region as "X,Y WxH" (slurp format). Used by the `mscreenshot` CLI's
    /// region bridge; not meant for direct use.
    SelectRegion,
}

/// Delivery flags shared by every capture area. If several are passed,
/// precedence is pin > edit > save > copy; the default is file + clipboard.
#[derive(Args, Debug, Default)]
pub struct Capture {
    /// Copy to clipboard only (no file, no editor).
    #[arg(long)]
    copy: bool,
    /// Save to file only (no clipboard, no editor).
    #[arg(long)]
    save: bool,
    /// Open the editor (satty / swappy) → save.
    #[arg(long)]
    edit: bool,
    /// Pin the capture on screen: a floating, always-on-top image (drag
    /// to move, scroll to zoom, Esc to close). Nothing is saved.
    #[arg(long)]
    pin: bool,
    /// Show no notification when the capture is done.
    #[arg(long)]
    no_notify: bool,
    /// Wait N seconds before capturing (catch menus / tooltips).
    #[arg(long, short = 'd')]
    delay: Option<u32>,
    /// Force a specific annotation editor (satty | swappy | gimp |
    /// krita). Implies `--edit`. Omit to use the default chain
    /// (`SCREENSHOT_EDITOR` env, then satty → swappy → gimp → krita).
    #[arg(value_name = "EDITOR")]
    editor: Option<String>,
}

impl Capture {
    fn target(&self) -> &'static str {
        // A named editor implies edit mode.
        if self.pin {
            "pin"
        } else if self.edit || self.editor.is_some() {
            "edit"
        } else if self.save {
            "save"
        } else if self.copy {
            "copy"
        } else {
            "default"
        }
    }
}

/// The capture as the shell reads it:
/// `"<area> <target> <delay> <editor> [no-notify]"`, `<editor>` being `-`
/// when unset.
fn spec(area: &str, c: &Capture) -> String {
    let editor = c.editor.as_deref().unwrap_or("-");
    let quiet = if c.no_notify { " no-notify" } else { "" };
    format!(
        "{area} {} {} {editor}{quiet}",
        c.target(),
        c.delay.unwrap_or(0)
    )
}

/// Fire the headless capture over IPC.
async fn capture(area: &str, c: &Capture) -> anyhow::Result<()> {
    shell().await?.screenshot_capture(&spec(area, c)).await?;
    Ok(())
}

pub async fn execute(command: ScreenshotCommands) -> anyhow::Result<()> {
    match command {
        ScreenshotCommands::Region(c) => capture("region", &c).await?,
        ScreenshotCommands::Window(c) => capture("window", &c).await?,
        ScreenshotCommands::Output(c) => capture("output", &c).await?,
        ScreenshotCommands::Full(c) => capture("full", &c).await?,
        ScreenshotCommands::Repeat(c) => capture("repeat", &c).await?,
        ScreenshotCommands::Cancel => shell().await?.screenshot_capture("cancel").await?,
        ScreenshotCommands::Ocr {
            lang,
            translate,
            to,
        } => {
            let mut args = vec!["ocr".to_string()];
            if let Some(lang) = lang {
                args.extend(["--lang".to_string(), lang]);
            }
            if translate {
                args.push("--translate".to_string());
            }
            if let Some(to) = to {
                args.extend(["--to".to_string(), to]);
            }
            run_mscreenshot(&args)?;
        }
        ScreenshotCommands::Measure => run_mscreenshot(&["measure".to_string()])?,
        ScreenshotCommands::Qr => run_mscreenshot(&["qr".to_string()])?,
        ScreenshotCommands::Palette { count } => {
            let mut args = vec!["palette".to_string()];
            if let Some(n) = count {
                args.extend(["--count".to_string(), n.to_string()]);
            }
            run_mscreenshot(&args)?;
        }
        ScreenshotCommands::SelectRegion => {
            let geom: String = shell().await?.select_region().await?;
            println!("{}", geom);
        }
    }
    Ok(())
}

/// Region tools (OCR, …) are one pipeline in the `mscreenshot` binary; run
/// it in the foreground so the exit status reaches the caller.
fn run_mscreenshot(args: &[String]) -> anyhow::Result<()> {
    let status = std::process::Command::new("mscreenshot")
        .args(args)
        .status()
        .map_err(|e| anyhow::anyhow!("spawn mscreenshot: {e}"))?;
    if !status.success() {
        anyhow::bail!("mscreenshot {} exited {status}", args.join(" "));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spec_names_no_notify_last_and_only_when_asked_for() {
        let mut c = Capture::default();
        assert_eq!(spec("region", &c), "region default 0 -");
        c.no_notify = true;
        assert_eq!(spec("region", &c), "region default 0 - no-notify");
        c.editor = Some("satty".into());
        c.delay = Some(3);
        assert_eq!(spec("window", &c), "window edit 3 satty no-notify");
    }
}
