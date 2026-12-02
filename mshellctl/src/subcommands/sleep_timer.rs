use crate::bus::shell;
use clap::Subcommand;

#[derive(Subcommand, Debug)]
pub enum SleepTimerCommands {
    /// Start (or restart) the timer: `30`, `45m`, `1h30m`.
    Start {
        /// Length in minutes, or with h / m units.
        minutes: String,
    },
    /// Move the end by ± minutes (`add 10`, `add -5`; default +5).
    Add {
        #[arg(allow_hyphen_values = true)]
        minutes: Option<String>,
    },
    /// Cancel the running timer.
    Stop,
    /// Time left and what happens at the end (or `off`).
    Status,
    /// What happens after the players are paused: nothing, suspend,
    /// poweroff (saved to `sleep_timer.end_action`).
    Action {
        /// nothing | suspend | poweroff
        action: String,
    },
}

pub async fn execute(command: Option<SleepTimerCommands>) -> anyhow::Result<()> {
    let (verb, arg) = match command {
        None | Some(SleepTimerCommands::Status) => ("status", String::new()),
        Some(SleepTimerCommands::Start { minutes }) => ("start", minutes),
        Some(SleepTimerCommands::Add { minutes }) => ("add", minutes.unwrap_or_default()),
        Some(SleepTimerCommands::Stop) => ("stop", String::new()),
        Some(SleepTimerCommands::Action { action }) => ("action", action),
    };
    let out: String = shell().await?.sleep_timer(verb, &arg).await?;
    println!("{out}");
    Ok(())
}
