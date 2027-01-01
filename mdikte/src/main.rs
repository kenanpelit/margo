//! The command line of mdikte, and the service itself (`mdikte run`).

use std::io::{BufRead, BufReader, IsTerminal, Read};
use std::process::ExitCode;

use chrono::{DateTime, Local};
use clap::{Parser, Subcommand, ValueEnum};
use mdikte::config::Config;
use mdikte::engines::{ENGINES, Engine, Needs};
use mdikte::service::{self, Paths};
use mdikte::store::{Row, Store};
use mdikte::{keys, ready, takeover};

/// Dictation for margo: press a key, talk, and the text is typed into the
/// window in front.
#[derive(Parser)]
#[command(name = "mdikte", version, arg_required_else_help = true)]
struct Arguments {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the service in the foreground (what the systemd unit does)
    Run,
    /// Start recording, or stop and write the text
    Toggle {
        /// Listen for the second language
        #[arg(long)]
        second: bool,
    },
    /// Start recording
    Start {
        /// Listen for the second language
        #[arg(long)]
        second: bool,
    },
    /// Stop recording and write the text
    Stop,
    /// Throw the recording away, or call off the text being made
    Cancel,
    /// Hold the recording, or go on with it
    Pause,
    /// Pick the text's length for the dictation being recorded
    Length { length: Length },
    /// Pick its formality
    Formality { formality: Formality },
    /// Say what it is doing
    Status {
        #[arg(long)]
        json: bool,
    },
    /// Print everything that happens, a line of JSON each
    Watch,
    /// List the last dictations
    History {
        /// How many; 0 for all
        #[arg(long, default_value_t = 20)]
        limit: usize,
        #[arg(long)]
        json: bool,
    },
    /// Print the text of a dictation: "last", or its number in the history
    Show {
        #[arg(default_value = "last")]
        which: String,
    },
    /// Delete dictations by their number in the history
    Delete {
        #[arg(required = true)]
        which: Vec<u64>,
    },
    /// Try a kept recording again; the text is copied
    Retry {
        #[arg(default_value = "last")]
        which: String,
    },
    /// List the engines that can listen or edit
    Engines,
    /// Store the API key of an engine, read from stdin; empty deletes it
    Key { engine: String },
    /// Read the settings again
    Reload,
    /// Give back the memory the models on this computer take.
    Unload,
    /// End the service
    Quit,
}

#[derive(Clone, Copy, ValueEnum)]
enum Length {
    Short,
    Normal,
    Long,
}

#[derive(Clone, Copy, ValueEnum)]
enum Formality {
    Casual,
    Neutral,
    Formal,
    /// The way it was spoken
    None,
}

fn word(value: impl ValueEnum) -> String {
    value
        .to_possible_value()
        .map_or_else(String::new, |value| value.get_name().to_string())
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
    match margo_fs::pipe::run(|| run(arguments.command)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("mdikte: {why}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> Result<(), String> {
    let paths = Paths::default();
    let second = |verb: &str, second: bool| {
        let which = if second { " second" } else { "" };
        format!("{verb}{which}")
    };
    let request = match command {
        Command::Run => return serve(paths),
        Command::Toggle { second: other } => second("toggle", other),
        Command::Start { second: other } => second("start", other),
        Command::Stop => "stop".into(),
        Command::Cancel => "cancel".into(),
        Command::Pause => "pause".into(),
        Command::Length { length } => format!("length {}", word(length)),
        Command::Formality { formality } => format!("formality {}", word(formality)),
        Command::Retry { which } => format!("retry {}", which.trim()),
        Command::Reload => "reload".into(),
        Command::Unload => "unload".into(),
        Command::Quit => "quit".into(),
        Command::Status { json } => return status(&paths, json),
        Command::Watch => return watch(&paths),
        Command::History { limit, json } => return history(&paths, limit, json),
        Command::Show { which } => return show(&paths, &which),
        Command::Delete { which } => return delete(&paths, &which),
        Command::Engines => return engines(&paths),
        Command::Key { engine } => return key(&engine),
    };
    let answer = service::ask(&paths.socket, &request)?;
    match answer["ok"].as_bool() {
        Some(true) => Ok(()),
        _ => Err(answer["error"].as_str().unwrap_or("it did not work").into()),
    }
}

fn serve(paths: Paths) -> Result<(), String> {
    let store = Store::new(&paths.data);
    match takeover::take_over(&takeover::Dikte::default(), &paths.config, &store) {
        Ok(Some(what)) => eprintln!("mdikte: {what}"),
        Ok(None) => {}
        // No reason not to run.
        Err(why) => eprintln!("mdikte: {why}"),
    }
    service::serve(paths)
}

fn status(paths: &Paths, json: bool) -> Result<(), String> {
    let status = service::ask(&paths.socket, "status")?;
    if json {
        println!("{status}");
        return Ok(());
    }
    let text = |key: &str| status[key].as_str().unwrap_or("").to_string();
    let name =
        |key: &str| Engine::from_id(&text(key)).map_or("nobody", |engine| engine.facts().name);
    println!("state      {}", text("state"));
    println!("language   {}", text("language"));
    println!("listens    {}", name("hearing"));
    println!("backup     {}", name("backup"));
    println!("edits      {}", name("editing"));
    let yes = |key: &str| if status[key] == true { "yes" } else { "no" };
    println!("hold key   {}", yes("keys"));
    println!("model in memory  {}", yes("loaded"));
    Ok(())
}

fn watch(paths: &Paths) -> Result<(), String> {
    let stream = service::connect(&paths.socket, "watch")?;
    for line in BufReader::new(stream).lines() {
        println!("{}", line.map_err(|why| why.to_string())?);
    }
    Ok(())
}

fn time(row: &Row) -> String {
    i64::try_from(row.at)
        .ok()
        .and_then(DateTime::from_timestamp_millis)
        .map(|at| {
            at.with_timezone(&Local)
                .format("%Y-%m-%d %H:%M")
                .to_string()
        })
        .unwrap_or_default()
}

fn history(paths: &Paths, limit: usize, json: bool) -> Result<(), String> {
    let rows = Store::new(&paths.data).history();
    let skip = match limit {
        0 => 0,
        limit => rows.len().saturating_sub(limit),
    };
    for row in &rows[skip..] {
        if json {
            let row = serde_json::to_string(row).map_err(|why| why.to_string())?;
            println!("{row}");
            continue;
        }
        let text = match row.error.as_str() {
            "" => row.text.replace('\n', " "),
            error => format!("failed: {error}"),
        };
        println!("{}  {}  {:5.1} s  {text}", row.at, time(row), row.seconds);
    }
    Ok(())
}

fn show(paths: &Paths, which: &str) -> Result<(), String> {
    let rows = Store::new(&paths.data).history();
    let row = match which {
        "last" => rows.last(),
        at => rows.iter().find(|row| row.at.to_string() == at),
    };
    let row = row.ok_or("there is no such dictation")?;
    if row.error.is_empty() {
        println!("{}", row.text);
        Ok(())
    } else {
        Err(format!("that one failed: {}", row.error))
    }
}

fn delete(paths: &Paths, which: &[u64]) -> Result<(), String> {
    let gone = Store::new(&paths.data)
        .remove(which)
        .map_err(|why| why.to_string())?;
    println!("{gone} deleted");
    Ok(())
}

fn engines(paths: &Paths) -> Result<(), String> {
    let config = Config::load(&paths.config)?;
    println!(
        "{:<13} {:<21} {:<8} {:<6} {:<12} ready",
        "id", "name", "listens", "edits", "words go to"
    );
    for facts in ENGINES {
        let yes = |able: bool| if able { "yes" } else { "-" };
        let why = ready::missing(facts.engine, facts.hears, &config, &paths.data);
        println!(
            "{:<13} {:<21} {:<8} {:<6} {:<12} {}",
            facts.engine.id(),
            facts.name,
            yes(facts.hears),
            yes(facts.edits),
            facts.goes_to.unwrap_or("nobody"),
            why.map_or("yes".into(), |why| format!("no: {why}")),
        );
    }
    Ok(())
}

fn key(engine: &str) -> Result<(), String> {
    let engine = Engine::from_id(engine)
        .filter(|engine| matches!(engine.facts().needs, Needs::Key | Needs::Address))
        .ok_or_else(|| format!("{engine} is not an engine with a key"))?;
    if std::io::stdin().is_terminal() {
        // It would stay on the screen and in the scrollback.
        return Err("pass the key on stdin, e.g. pass show groq | mdikte key groq".into());
    }
    let mut key = String::new();
    std::io::stdin()
        .take(4096)
        .read_to_string(&mut key)
        .map_err(|why| why.to_string())?;
    keys::set(engine, key.lines().next().unwrap_or(""))
}
