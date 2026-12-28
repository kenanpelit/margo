//! `mtm session ...` — create/list/kill/attach/layout/term.

use crate::config::Config;
use crate::tmux;
use anyhow::{Result, bail};
use clap::Subcommand;
use std::io::Write;
use std::process::Command;

#[derive(Subcommand, Debug)]
pub enum SessionCommands {
    /// Create a new session (or attach if it already exists)
    #[command(aliases = ["c"])]
    Create {
        /// Defaults to the current directory / git worktree name
        name: Option<String>,
        /// Open a layout template (1-5) in a freshly created session
        #[arg(value_parser = layout_number())]
        layout: Option<u8>,
    },
    /// List every tmux session
    #[command(aliases = ["l", "ls"])]
    List,
    /// Terminate a session
    #[command(aliases = ["k"])]
    Kill { name: String },
    /// Attach to (or switch to) an existing session
    #[command(aliases = ["a"])]
    Attach { name: String },
    /// Open a new window with a panel layout template (1-5)
    #[command(aliases = ["lo"], allow_missing_positional = true)]
    Layout {
        /// Session to open it in [default: the one mtm runs in]
        name: Option<String>,
        /// 1 one pane, 2 two rows, 3 L shape, 4 grid, 5 five panes
        #[arg(value_parser = layout_number())]
        number: u8,
    },
    /// Open a session in a new terminal window (kitty/alacritty)
    #[command(aliases = ["t"])]
    Term {
        terminal: String,
        name: String,
        #[arg(value_parser = layout_number())]
        layout: Option<u8>,
    },
}

fn layout_number() -> clap::builder::RangedI64ValueParser<u8> {
    clap::value_parser!(u8).range(1..=LAYOUTS.len() as i64)
}

pub fn run(cmd: SessionCommands, cfg: &Config) -> Result<()> {
    tmux_required()?;
    match cmd {
        SessionCommands::Create { name, layout } => {
            let name = name.unwrap_or_else(tmux::session_name_from_cwd);
            create_session(&name, layout, cfg)
        }
        SessionCommands::List => list_sessions(),
        SessionCommands::Kill { name } => kill_session(&name),
        SessionCommands::Attach { name } => {
            if !tmux::has_session_exact(&name) {
                bail!("session '{name}' not found");
            }
            tmux::attach_or_switch(&name)
        }
        SessionCommands::Layout { name, number } => {
            let session = match name {
                Some(name) => tmux::session_id(&name)?,
                None => tmux::current_session_id()?,
            };
            open_layout(&session, number, cfg)
        }
        SessionCommands::Term {
            terminal,
            name,
            layout,
        } => open_in_terminal(&terminal, &name, layout.unwrap_or(1)),
    }
}

fn tmux_required() -> Result<()> {
    if !tmux::installed() {
        bail!("tmux is not installed");
    }
    Ok(())
}

/// List every session with window count / attached count, mirroring
/// `tm.sh`'s `list_sessions` format string.
fn list_sessions() -> Result<()> {
    let out = tmux::run(&[
        "list-sessions",
        "-F",
        "#{session_name}: #{session_windows} window(s), #{session_attached} attached#{?session_grouped, (grouped),}",
    ]);
    match out {
        Ok(text) => {
            println!("Sessions:");
            for line in text.lines() {
                println!("  • {line}");
            }
        }
        Err(_) => println!("No active sessions"),
    }
    Ok(())
}

fn kill_session(name: &str) -> Result<()> {
    if !tmux::has_session_exact(name) {
        bail!("session '{name}' not found");
    }

    if tmux::is_in_tmux() {
        let current = tmux::run(&["display-message", "-p", "#S"])
            .unwrap_or_default()
            .trim()
            .to_string();
        if current == name {
            print!("You are currently inside this session. Kill it anyway? (y/N): ");
            std::io::stdout().flush().ok();
            let mut answer = String::new();
            std::io::stdin().read_line(&mut answer).ok();
            if !answer.trim().eq_ignore_ascii_case("y") {
                println!("Cancelled");
                return Ok(());
            }
        }
    }

    // The server also holds every other session: a failure here is reported,
    // never answered by restarting it.
    tmux::run(&["kill-session", "-t", &tmux::target(name)])?;
    println!("Session '{name}' killed");
    Ok(())
}

/// Create `name` (or attach if it already exists). Existing-but-detached
/// sessions attach straight away; existing sessions already attached
/// elsewhere get a fresh window first (matches `tm.sh create_session`'s
/// "someone else is using this session" case).
fn create_session(name: &str, layout: Option<u8>, cfg: &Config) -> Result<()> {
    tmux::validate_session_name(name)?;

    if tmux::has_session_exact(name) {
        println!("Session '{name}' already exists, attaching...");
        if !tmux::is_in_tmux() {
            let attached = tmux::run(&["list-sessions"])
                .unwrap_or_default()
                .lines()
                .any(|l| l.starts_with(&format!("{name}: ")) && l.contains("(attached)"));
            if attached {
                println!("Session is attached elsewhere, opening a new window...");
                let _ = tmux::ok(&["new-window", "-t", &tmux::target(name)]);
            }
        }
        return tmux::attach_or_switch(name);
    }

    println!("Creating session '{name}'...");
    let session = tmux::run(&["new-session", "-dP", "-F", "#{session_id}", "-s", name])?;

    if let Some(n) = layout {
        open_layout(session.trim(), n, cfg)?;
    }

    println!("Session created, attaching...");
    tmux::attach_or_switch(name)
}

/// One layout template: which pane is split, how, and how large the new pane
/// gets. Panes count in the order they are made, the window's own is 0.
struct Layout {
    splits: &'static [(usize, &'static str, &'static str)],
    focus: usize,
}

/// Templates 1-5.
const LAYOUTS: [Layout; 5] = [
    Layout {
        splits: &[],
        focus: 0,
    },
    Layout {
        splits: &[(0, "-v", "80%")],
        focus: 1,
    },
    Layout {
        splits: &[(0, "-h", "80%"), (1, "-v", "85%")],
        focus: 2,
    },
    Layout {
        splits: &[(0, "-h", "80%"), (1, "-v", "80%"), (0, "-v", "80%")],
        focus: 2,
    },
    Layout {
        splits: &[
            (0, "-h", "70%"),
            (1, "-h", "50%"),
            (0, "-v", "50%"),
            (3, "-v", "50%"),
        ],
        focus: 2,
    },
];

/// Open layout `number` in a new window of the session with the id `session`.
///
/// The window gets no name: `new-window -n` would turn off tmux's
/// `automatic-rename` for it. Panes are addressed by id, since their index
/// depends on `pane-base-index` and moves with every split.
fn open_layout(session: &str, number: u8, cfg: &Config) -> Result<()> {
    let Some(layout) = LAYOUTS.get(usize::from(number).wrapping_sub(1)) else {
        bail!(
            "invalid layout number: {number} (must be 1-{})",
            LAYOUTS.len()
        );
    };
    let cwd = if cfg.layout_cwd.is_empty() {
        std::env::var("HOME").unwrap_or_default()
    } else {
        cfg.layout_cwd.clone()
    };
    let pane = |args: &[&str]| -> Result<String> {
        let mut args = args.to_vec();
        args.extend(["-c", &cwd, "-P", "-F", "#{pane_id}"]);
        Ok(tmux::run(&args)?.trim().to_string())
    };

    let mut panes = vec![pane(&["new-window", "-t", &format!("{session}:")])?];
    for (from, axis, size) in layout.splits {
        panes.push(pane(&[
            "split-window",
            axis,
            "-l",
            size,
            "-t",
            &panes[*from],
        ])?);
    }
    tmux::run(&["select-pane", "-t", &panes[layout.focus]])?;
    println!("Layout {number} opened");
    Ok(())
}

/// Open a session in a fresh terminal window, spawning `mtm session
/// create <name> <layout>` inside it — `tm.sh`'s `open_session_in_terminal`,
/// pointed at our own binary instead of re-invoking a shell script path.
fn open_in_terminal(terminal: &str, name: &str, layout: u8) -> Result<()> {
    let class = format!("tmux-{name}");
    let title = format!("Tmux: {name}");
    let cwd = std::env::current_dir().unwrap_or_default();
    let self_exe = std::env::current_exe().unwrap_or_else(|_| "mtm".into());

    let spawned = match terminal {
        "kitty" => Command::new("kitty")
            .args(["--class", &class, "--title", &title])
            .arg("--directory")
            .arg(&cwd)
            .arg("-e")
            .arg(&self_exe)
            .args(["session", "create", name, &layout.to_string()])
            .spawn(),
        "alacritty" => Command::new("alacritty")
            .args(["--class", &class, "--title", &title])
            .arg("--working-directory")
            .arg(&cwd)
            .arg("-e")
            .arg(&self_exe)
            .args(["session", "create", name, &layout.to_string()])
            .spawn(),
        other => bail!("unsupported terminal '{other}' (supported: kitty, alacritty)"),
    };

    spawned.map_err(|e| anyhow::anyhow!("failed to launch {terminal}: {e}"))?;
    println!("Terminal launched: '{name}'");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_layout_only_uses_panes_it_has_made() {
        for layout in &LAYOUTS {
            for (made, (from, ..)) in layout.splits.iter().enumerate() {
                assert!(*from <= made);
            }
            assert!(layout.focus <= layout.splits.len());
        }
    }
}
