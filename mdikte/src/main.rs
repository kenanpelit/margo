//! The command line of mdikte, and the service itself (`mdikte run`).

use std::io::{BufRead, BufReader, IsTerminal, Read};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use chrono::{DateTime, Local};
use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use mdikte::config::Config;
use mdikte::dictation::{Real, Tools};
use mdikte::engines::{ENGINES, Engine, Needs};
use mdikte::files::Wanted;
use mdikte::local::Server;
use mdikte::meeting::Shelf;
use mdikte::models::{Kind, installed};
use mdikte::program::Stop;
use mdikte::service::{self, Paths};
use mdikte::store::{Row, Store};
use mdikte::{download, files, keys, ready, takeover};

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
    /// Speak a command to the assistant; again to end it. The answer is typed
    Command,
    /// Speak a question about the selected text; again to end it
    Question,
    /// Let the next command begin a new conversation
    NewConversation,
    /// Record a meeting, and list what was recorded
    Meeting {
        #[command(subcommand)]
        what: Option<MeetingCommand>,
    },
    /// Write down an audio or video file
    Transcribe {
        file: PathBuf,
        /// Write subtitles too
        #[arg(long)]
        srt: bool,
        /// Put the text right with the engine that edits
        #[arg(long)]
        edit: bool,
        /// Say who speaks, with an engine that can tell
        #[arg(long)]
        speakers: bool,
        /// Write next to the file, and not to the terminal
        #[arg(long)]
        save: bool,
    },
    /// Have every engine that listens write down the same recording: a file,
    /// or a kept dictation by its number in the history
    Compare {
        #[arg(default_value = "last")]
        what: String,
    },
    /// List the whisper models there are
    Models,
    /// Get a whisper model
    Download {
        #[arg(default_value = "large-v3-turbo-q5_0")]
        model: String,
    },
    /// Put a text of the history into the window in front
    Put {
        #[arg(default_value = "last")]
        which: String,
    },
    /// Print the completions for a shell
    #[command(hide = true)]
    Completions { shell: clap_complete::Shell },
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

#[derive(Subcommand)]
enum MeetingCommand {
    /// Start, or stop and write the minutes
    Toggle,
    Start,
    /// Stop, and write the minutes
    Stop,
    /// Stop, and keep nothing
    Cancel,
    /// List them
    List,
    /// Print the minutes and the transcript
    Show {
        #[arg(default_value = "last")]
        which: String,
    },
    /// Write the minutes of a recorded meeting again
    Write {
        #[arg(default_value = "last")]
        which: String,
    },
    Delete {
        which: String,
    },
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
        Command::Command => "command".into(),
        Command::Question => "question".into(),
        Command::NewConversation => "new-conversation".into(),
        Command::Put { which } => format!("put {}", which.trim()),
        Command::Meeting { what } => {
            match meetings(&paths, what.unwrap_or(MeetingCommand::List))? {
                Some(request) => request,
                None => return Ok(()),
            }
        }
        Command::Transcribe {
            file,
            srt,
            edit,
            speakers,
            save,
        } => {
            let wanted = Wanted {
                times: srt,
                edit,
                speakers,
            };
            return transcribe(&paths, &file, wanted, save);
        }
        Command::Compare { what } => return compare(&paths, &what),
        Command::Models => return models(&paths),
        Command::Completions { shell } => {
            let mut out = std::io::stdout();
            clap_complete::generate(shell, &mut Arguments::command(), "mdikte", &mut out);
            return Ok(());
        }
        Command::Download { model } => return fetch(&paths, &model),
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

/// What the service has to be asked for, if anything.
fn meetings(paths: &Paths, what: MeetingCommand) -> Result<Option<String>, String> {
    let shelf = Shelf::new(&paths.data);
    let find = |which: &str| shelf.find(which).ok_or("there is no such meeting");
    Ok(Some(match what {
        MeetingCommand::Toggle => "meeting toggle".into(),
        MeetingCommand::Start => "meeting start".into(),
        MeetingCommand::Stop => "meeting stop".into(),
        MeetingCommand::Cancel => "meeting cancel".into(),
        MeetingCommand::Write { which } => format!("meeting write {}", find(&which)?.id),
        MeetingCommand::List => {
            for meeting in shelf.list() {
                let title = match (meeting.title.as_str(), meeting.error.as_str()) {
                    ("", "") => "not written yet".to_string(),
                    ("", error) => format!("not written: {error}"),
                    (title, _) => title.to_string(),
                };
                let (when, minutes) = (meeting.when(), meeting.seconds / 60.0);
                println!("{}  {when}  {minutes:5.1} min  {title}", meeting.id);
            }
            return Ok(None);
        }
        MeetingCommand::Show { which } => {
            let path = shelf.document(&find(&which)?.id);
            let text = std::fs::read_to_string(path).map_err(|why| why.to_string())?;
            print!("{text}");
            return Ok(None);
        }
        MeetingCommand::Delete { which } => {
            let id = find(&which)?.id;
            shelf.remove(&id).map_err(|why| why.to_string())?;
            println!("{id} deleted");
            return Ok(None);
        }
    }))
}

/// The engines in this process, with servers of their own: the service may be
/// in the middle of something, or not run at all.
fn with_engines<T>(
    paths: &Paths,
    run: impl FnOnce(&Config, &Store, &Real) -> Result<T, String>,
) -> Result<T, String> {
    let config = Config::load(&paths.config)?;
    let store = Store::new(&paths.data);
    let scratch = std::env::temp_dir().join(format!("mdikte-{}", std::process::id()));
    std::fs::create_dir(&scratch).map_err(|why| why.to_string())?;
    let result = {
        let whisper = Server::new("whisper", None, &scratch);
        let llama = Server::new("llama", Some("/health"), &scratch);
        let real = Real {
            config: &config,
            whisper: &whisper,
            llama: &llama,
            store: &store,
        };
        run(&config, &store, &real)
    };
    let _ = std::fs::remove_dir_all(&scratch);
    result
}

fn transcribe(paths: &Paths, file: &Path, wanted: Wanted, save: bool) -> Result<(), String> {
    with_engines(paths, |config, store, real| {
        let stop = Stop::default();
        let say = |stage: &str| {
            if std::io::stderr().is_terminal() {
                eprintln!("{stage}");
            }
        };
        say("Reading the file…");
        let written = files::read(file, &stop)
            .and_then(|sound| files::transcribe(&sound, wanted, config, store, real, &stop, &say))
            .map_err(|why| why.message)?;
        let wrap = config.files.wrap as usize;
        if save {
            for path in files::save(file, &written, wrap)? {
                println!("{}", path.display());
            }
        } else if wanted.times {
            print!("{}", files::srt(&written.text, &written.lines, wrap));
        } else {
            println!("{}", written.text);
        }
        if written.warning.is_empty() {
            Ok(())
        } else {
            Err(written.warning)
        }
    })
}

fn compare(paths: &Paths, what: &str) -> Result<(), String> {
    with_engines(paths, |config, store, real| {
        let stop = Stop::default();
        let file = Path::new(what);
        let sound = if file.is_file() {
            files::read(file, &stop).map_err(|why| why.message)?
        } else {
            let row = store
                .history()
                .into_iter()
                .rfind(|row| {
                    !row.audio.is_empty() && (what == "last" || row.at.to_string() == what)
                })
                .ok_or("there is no such file, and no such dictation with a recording")?;
            store.sound(&row).map_err(|why| why.to_string())?
        };
        println!("{:.1} s of sound", sound.seconds());
        let hint = store.dictionary().hint(0);
        for facts in ENGINES.iter().filter(|facts| facts.hears) {
            if ready::missing(facts.engine, true, config, &paths.data).is_some() {
                continue;
            }
            if facts.engine == Engine::Whisper {
                // The model is read in once, and not for every dictation.
                real.preload()?;
            }
            let began = Instant::now();
            let heard = real.hear(facts.engine, &sound, &config.language, &hint, "", &stop);
            let text = heard.unwrap_or_else(|why| format!("failed: {why}"));
            let seconds = began.elapsed().as_secs_f64();
            println!("{:<21} {seconds:5.1} s  {text}", facts.name);
        }
        Ok(())
    })
}

fn models(paths: &Paths) -> Result<(), String> {
    let config = Config::load(&paths.config)?;
    let here = installed(Kind::Whisper, &config.local, &paths.data);
    for model in download::MODELS {
        let mark = if here.iter().any(|name| name == model.name) {
            "here"
        } else {
            ""
        };
        let (name, size) = (download::short(model.name), model.bytes / 1_000_000);
        println!("{name:<21} {size:>5} MB  {mark:<5} {}", model.about);
    }
    Ok(())
}

fn fetch(paths: &Paths, name: &str) -> Result<(), String> {
    let model = download::find(name).ok_or("there is no such model; see mdikte models")?;
    let shown = std::cell::Cell::new(0);
    let progress = |here: u64| {
        let percent = here * 100 / model.bytes;
        if percent >= shown.get() + 10 {
            shown.set(percent);
            eprintln!("{percent} %");
        }
    };
    let path = download::fetch(model, &paths.data, &Stop::default(), &progress)?;
    println!("{}", path.display());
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
