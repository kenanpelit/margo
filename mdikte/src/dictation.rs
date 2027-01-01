//! From a recording to a text in the window: written down, put right, kept in
//! the history, delivered, learned from.
//!
//! Speech cannot be said again. Whatever goes wrong here, either the text or
//! the recording is still there afterwards.

use std::time::{Duration, Instant};

use crate::agents::{self, Ask};
use crate::assistant::{self, Answer};
use crate::config::{Config, Deliver, Text};
use crate::deliver::{self, Delivered};
use crate::engines::{Engine, Needs};
use crate::files::{Ears, Line};
use crate::hear::{self, Ear};
use crate::http::Error;
use crate::local::{Lease, Server};
use crate::meeting::Secretary;
use crate::models::{self, Kind};
use crate::profiles::{Choice, language_name};
use crate::program::Stop;
use crate::prompts::{self, Cleanup};
use crate::ready;
use crate::record::{CHUNK_SECONDS, Sound};
use crate::store::{Row, Store};
use crate::text::harmless;
use crate::{chat, keys, postscript, spoken, vad};

/// Waits before asking again when it was the moment that was bad and not the
/// request: a rate limit mostly lasts a minute or less.
const WAITS: [u64; 4] = [10, 30, 60, 120];
/// An agent opens a whole session, which takes longer than a plain request.
const AGENT_TIMEOUT: Duration = Duration::from_secs(120);
/// The minutes of an hour, or a file's worth of text.
const LONG_TIMEOUT: Duration = Duration::from_secs(600);

/// What a recording is for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Purpose {
    #[default]
    Dictation,
    /// For the assistant; its answer goes where a text would.
    Command,
    /// About this text, which is selected. The answer is shown.
    Question(String),
}

impl Purpose {
    /// As it is stored and told.
    pub fn id(&self) -> &'static str {
        match self {
            Purpose::Dictation => "",
            Purpose::Command => "command",
            Purpose::Question(_) => "question",
        }
    }
}

/// A recording to be made into a text.
#[derive(Debug, Clone, Default)]
pub struct Job {
    pub sound: Sound,
    /// Other than the settings' one when the second key was held.
    pub language: String,
    pub choice: Choice,
    /// Other than the settings say.
    pub deliver: Option<Deliver>,
    /// The failed dictation this is another try of.
    pub again: Option<Row>,
    pub purpose: Purpose,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Done {
        row: Row,
        delivered: Delivered,
    },
    /// To be shown and not delivered.
    Answered {
        row: Row,
        answer: Answer,
    },
    /// Something other than a dictation is done.
    Told(String),
    /// Nobody spoke, or nothing was left of it.
    Nothing(String),
    /// The recording was kept, if that was possible.
    Failed(String),
    Stopped,
}

/// The parts that reach out of this process.
pub trait Tools {
    /// The words in a recording; put right by `rules` when there are any.
    fn hear(
        &self,
        engine: Engine,
        sound: &Sound,
        language: &str,
        hint: &str,
        rules: &str,
        stop: &Stop,
    ) -> Result<String, Error>;
    fn edit(&self, text: &str, rules: &str, stop: &Stop) -> Result<String, Error>;
    fn answer(
        &self,
        said: &str,
        purpose: &Purpose,
        stop: &Stop,
        say: &dyn Fn(&str),
    ) -> Result<Answer, Error>;
    fn deliver(&self, text: &str, settings: &Text) -> Result<Delivered, String>;
    /// Wait, and say whether it was called off meanwhile.
    fn wait(&self, time: Duration, stop: &Stop) -> bool {
        let end = Instant::now() + time;
        while !stop.stopped() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(50));
        }
        stop.stopped()
    }
}

/// What the indicator says while a text is put right. It is the only sign
/// after the recording that what was picked on it counts.
pub fn editing_stage(choice: &Choice) -> String {
    let length = match choice.length.as_str() {
        "short" => "keeping it short",
        "normal" => "keeping a normal length",
        "long" => "keeping the full wording",
        _ => "",
    };
    let formality = match choice.formality.as_deref() {
        Some("casual") => "in a casual tone",
        Some("neutral") => "in a neutral tone",
        Some("formal") => "in a formal tone",
        _ => "",
    };
    let mut stage = if !choice.translate_to.is_empty() {
        format!(
            "Translating into {}",
            language_name(&choice.translate_to, false)
        )
    } else if choice.shown {
        let name = match choice.name.as_str() {
            "" => "Default",
            name => name,
        };
        format!("Cleaning up ({name})")
    } else {
        "Cleaning up".to_string()
    };
    for picked in [length, formality].iter().filter(|p| !p.is_empty()) {
        stage += ", ";
        stage += picked;
    }
    stage + "…"
}

/// One dictation under way.
struct Run<'a> {
    job: &'a Job,
    config: &'a Config,
    store: &'a Store,
    tools: &'a dyn Tools,
    stop: &'a Stop,
    say: &'a dyn Fn(&str),
    began: Instant,
}

/// Make a text of `job` and put it where the settings say. `say` is told what
/// is being done, for the indicator.
pub fn run(
    job: &Job,
    config: &Config,
    store: &Store,
    tools: &dyn Tools,
    stop: &Stop,
    say: &dyn Fn(&str),
) -> Outcome {
    Run {
        job,
        config,
        store,
        tools,
        stop,
        say,
        began: Instant::now(),
    }
    .run()
}

impl Run<'_> {
    fn run(&self) -> Outcome {
        let (job, config) = (self.job, self.config);
        if let Some(message) = self.silence() {
            return Outcome::Nothing(message);
        }
        let seconds = job.sound.seconds();
        let language = match job.language.as_str() {
            "" => config.language.as_str(),
            own => own,
        };
        let dictionary = self.store.dictionary();
        let hint = dictionary.hint(0);
        let glossary = dictionary.glossary();
        let dictating = job.purpose == Purpose::Dictation;
        let translating = dictating && !job.choice.translate_to.is_empty();
        let editing = dictating && config.editing.enabled || translating;
        let rules = if editing {
            Cleanup {
                custom: &config.editing.prompt,
                glossary: &glossary,
                turkish: language == "tr",
                translate_only: !config.editing.enabled,
                choice: Some(&job.choice),
                ..Cleanup::default()
            }
            .prompt()
        } else {
            String::new()
        };

        // One question instead of two where the same model can do both. Not
        // with spoken commands: they are looked for in what was said.
        let both = editing
            && config.hearing.engine.listens_by_rules()
            && config.editing.engine == config.hearing.engine
            && !config.text.spoken_commands;
        let (raw, engine) = match self.listen(language, &hint, if both { &rules } else { "" }) {
            Ok(heard) => heard,
            Err(why) if why.stopped => return Outcome::Stopped,
            Err(why) => return self.failed(&why.message),
        };
        let edited_already = both && engine == config.hearing.engine;
        if config.recording.drop_invented && vad::looks_invented(&raw, seconds) {
            let phrase = crate::text::head(&raw, 60);
            return self.nothing(format!("Discarded a stock phrase: “{phrase}”"));
        }
        let said = if config.text.spoken_commands {
            spoken::apply(&raw)
        } else {
            raw.clone()
        };
        if said.trim().is_empty() {
            return self.nothing("Everything that was said was taken back.".into());
        }
        if !dictating {
            return self.answer(&said, language, engine);
        }

        let mut warnings: Vec<String> = Vec::new();
        let mut text = said.clone();
        let mut translated = translating;
        if editing && !edited_already {
            (self.say)(&editing_stage(&job.choice));
            match self.tools.edit(&said, &rules, self.stop) {
                Ok(edited) => text = harmless(&edited),
                Err(why) if why.stopped => return Outcome::Stopped,
                Err(why) if translating => {
                    translated = false;
                    warnings.push(format!(
                        "Translation failed, so the original was copied and not typed: {why}"
                    ));
                }
                Err(why) => warnings.push(why.message),
            }
        }
        if !config.text.script.trim().is_empty() {
            let program = &job.choice.program;
            match postscript::run(&config.text.script, &text, language, program) {
                Ok(result) => text = result,
                Err(why) => warnings.push(why),
            }
        }
        if self.stop.stopped() {
            return Outcome::Stopped;
        }

        // Before it is delivered: the history says what was dictated, and a
        // window that refuses the text must not take it along.
        let heard_by = name(engine, config.hearing.model(engine));
        let edited_by = if editing {
            let engine = config.editing.engine;
            name(engine, config.editing.model(engine))
        } else {
            String::new()
        };
        let mut row = self.row(Row {
            elapsed: tenths(self.began.elapsed().as_secs_f64()),
            heard_by,
            edited_by,
            language: language.to_string(),
            raw: raw.clone(),
            text: text.clone(),
            warning: warnings.join("\n"),
            audio: if config.history.keep_audio {
                self.keep()
            } else {
                String::new()
            },
            ..Row::default()
        });
        row = self.write(row);

        let mut settings = config.text.clone();
        settings.deliver = job.deliver.unwrap_or(settings.deliver);
        if translating && !translated {
            // Another language than the one asked for, put where it was meant
            // to go, would be a wrong result that looks like a right one.
            settings.deliver = Deliver::Copy;
        }
        let delivered = match self.tools.deliver(&text, &settings) {
            Ok(delivered) => delivered,
            Err(why) => {
                row.warning = join(&row.warning, &why);
                let _ = self.store.replace(&row);
                return Outcome::Failed(format!("{why} The text is in the history."));
            }
        };
        if let Delivered::OnlyCopied(why) = &delivered {
            row.warning = join(&row.warning, &format!("Copied, but pasting failed: {why}"));
            let _ = self.store.replace(&row);
        }

        if config.dictionary.learn
            && config.editing.enabled
            && !translating
            && row.warning.is_empty()
            && job.again.is_none()
        {
            let learned = self
                .store
                .change_dictionary(|d| d.learn(&raw, &text, language).is_some());
            if let Err(why) = learned {
                eprintln!("mdikte: could not learn from the dictation: {why}");
            }
        }
        Outcome::Done { row, delivered }
    }

    /// Hand what was said to the assistant.
    fn answer(&self, said: &str, language: &str, heard_by: Engine) -> Outcome {
        let (job, config) = (self.job, self.config);
        let engine = config.assistant.engine;
        (self.say)(&format!("Asking {}…", engine.facts().name));
        let answer = match self.tools.answer(said, &job.purpose, self.stop, self.say) {
            Ok(answer) => answer,
            Err(why) if why.stopped => return Outcome::Stopped,
            Err(why) => return self.failed(&why.message),
        };
        let mut row = self.write(self.row(Row {
            elapsed: tenths(self.began.elapsed().as_secs_f64()),
            heard_by: name(heard_by, config.hearing.model(heard_by)),
            edited_by: name(engine, config.assistant.model()),
            language: language.to_string(),
            raw: said.to_string(),
            text: answer.text.clone(),
            warning: answer.warning.clone(),
            ..Row::default()
        }));
        if job.purpose != Purpose::Command {
            return Outcome::Answered { row, answer };
        }
        let mut settings = config.text.clone();
        if let Some(deliver) = job.deliver {
            settings.deliver = deliver;
        } else if !config.assistant.type_answer {
            settings.deliver = Deliver::Copy;
        }
        match self.tools.deliver(&answer.text, &settings) {
            Ok(delivered) => Outcome::Done { row, delivered },
            Err(why) => {
                row.warning = join(&row.warning, &why);
                let _ = self.store.replace(&row);
                Outcome::Failed(format!("{why} The answer is in the history."))
            }
        }
    }

    /// What to say of a recording with nothing in it but the room.
    fn silence(&self) -> Option<String> {
        let settings = &self.config.recording;
        if !settings.skip_silent || self.job.again.is_some() {
            return None;
        }
        let levels = &self.job.sound.levels;
        let stats = vad::analyse(levels, CHUNK_SECONDS, settings.speech_margin_db);
        let limits = vad::Limits {
            silence_db: settings.silence_db,
            margin_db: settings.speech_margin_db,
            min_voiced_seconds: settings.min_voiced_seconds,
        };
        vad::is_silent(&stats, &limits).then(|| {
            // "No speech" next to a loud level would read as a broken
            // microphone.
            let what = if stats.speech_db < settings.silence_db {
                "No speech detected"
            } else {
                "No speech above the background noise"
            };
            format!("{what} ({:.0} dB)", stats.speech_db)
        })
    }

    /// Have the recording written down: by the engine chosen, by the other one
    /// when that fails, and again later when it was only a bad moment.
    fn listen(&self, language: &str, hint: &str, rules: &str) -> Result<(String, Engine), Error> {
        let hearing = &self.config.hearing;
        let ask = |engine: Engine, rules: &str| {
            self.tools
                .hear(engine, &self.job.sound, language, hint, rules, self.stop)
                .map(|text| (text, engine))
        };
        let mut backup = hearing.backup;
        let mut waits = WAITS.iter().enumerate();
        loop {
            (self.say)("Transcribing…");
            let why = match ask(hearing.engine, rules) {
                Err(why) if !why.stopped => why,
                done => return done,
            };
            if let Some(engine) = backup {
                eprintln!("mdikte: {why}");
                (self.say)(&format!("Trying {}…", engine.facts().name));
                match ask(engine, "") {
                    Err(second) if !second.stopped => {
                        eprintln!("mdikte: the backup failed too: {second}");
                        if !second.retry {
                            backup = None;
                        }
                    }
                    done => return done,
                }
            }
            let Some((tried, seconds)) = waits.next().filter(|_| why.retry) else {
                return Err(why);
            };
            (self.say)(&format!(
                "{why} Trying again in {seconds} s ({}/{})…",
                tried + 2,
                WAITS.len() + 1
            ));
            // Called off while waiting, it ends with the reason it waited for,
            // and the recording is kept.
            if self.tools.wait(Duration::from_secs(*seconds), self.stop) {
                return Err(why);
            }
        }
    }

    fn row(&self, row: Row) -> Row {
        let choice = &self.job.choice;
        Row {
            at: self.job.again.as_ref().map_or(0, |again| again.at),
            seconds: tenths(self.job.sound.seconds()),
            profile: choice.name.clone(),
            profile_id: choice.id.clone(),
            program: choice.program.clone(),
            length: choice.length.clone(),
            formality: choice.formality.clone(),
            translate_to: choice.translate_to.clone(),
            purpose: self.job.purpose.id().to_string(),
            ..row
        }
    }

    /// Into the history, in the place of the failure it was another try of.
    fn write(&self, row: Row) -> Row {
        if self.job.again.is_some() && matches!(self.store.replace(&row), Ok(true)) {
            return row;
        }
        match self.store.add(row.clone(), self.config.history.limit) {
            Ok(row) => row,
            Err(why) => {
                eprintln!("mdikte: could not write the history: {why}");
                row
            }
        }
    }

    /// The name of the kept recording, empty when it could not be kept.
    fn keep(&self) -> String {
        // Another try reads a recording that is kept already.
        if let Some(again) = &self.job.again {
            return again.audio.clone();
        }
        self.store.keep(&self.job.sound).unwrap_or_else(|why| {
            eprintln!("mdikte: could not keep the recording: {why}");
            String::new()
        })
    }

    /// Another try was asked for by hand, so its recording stays; the first
    /// time there is nothing worth keeping.
    fn nothing(&self, message: String) -> Outcome {
        if self.job.again.is_some() {
            return self.failed(&message);
        }
        Outcome::Nothing(message)
    }

    fn failed(&self, why: &str) -> Outcome {
        let engine = self.config.hearing.engine;
        let row = self.row(Row {
            elapsed: tenths(self.began.elapsed().as_secs_f64()),
            heard_by: name(engine, self.config.hearing.model(engine)),
            language: self.job.language.clone(),
            error: why.to_string(),
            audio: self.keep(),
            ..Row::default()
        });
        let row = self.write(row);
        Outcome::Failed(if row.audio.is_empty() {
            why.to_string()
        } else {
            format!("{why} The recording was kept in the history.")
        })
    }
}

fn join(one: &str, other: &str) -> String {
    if one.is_empty() {
        other.to_string()
    } else {
        format!("{one}\n{other}")
    }
}

fn tenths(seconds: f64) -> f64 {
    (seconds * 10.0).round() / 10.0
}

fn name(engine: Engine, model: &str) -> String {
    match model {
        "" => engine.id().to_string(),
        model => format!("{}/{model}", engine.id()),
    }
}

/// The engines themselves.
pub struct Real<'a> {
    pub config: &'a Config,
    pub whisper: &'a Server,
    pub llama: &'a Server,
    pub store: &'a Store,
}

impl Real<'_> {
    fn ask<'a>(&self, model: &'a str, effort: &'a str, stop: &'a Stop) -> Ask<'a> {
        Ask {
            model,
            effort,
            timeout: AGENT_TIMEOUT,
            stop,
        }
    }

    fn lease(&self, kind: Kind, model: &str) -> Result<Lease, Error> {
        let server = match kind {
            Kind::Whisper => self.whisper,
            Kind::Llama => self.llama,
        };
        models::command(kind, &self.config.local, model, self.store.dir())
            .and_then(|command| server.lease(&command))
            .map_err(Error::new)
    }

    /// Start the server for the model on this machine, so that the first
    /// dictation does not wait for it.
    pub fn preload(&self) -> Result<(), String> {
        let model = self.config.hearing.model(Engine::Whisper);
        self.lease(Kind::Whisper, model)
            .map(drop)
            .map_err(|why| why.message)
    }

    /// Address and key of a service.
    fn service(&self, engine: Engine) -> Result<(String, String), Error> {
        let address = ready::address(self.config, engine).map_err(Error::new)?;
        let key = keys::get(engine);
        if key.is_empty() && engine.facts().needs == Needs::Key {
            let name = engine.facts().name;
            return Err(Error::new(format!("There is no API key for {name}.")));
        }
        Ok((address, key))
    }

    fn chat<'a>(
        &'a self,
        engine: Engine,
        (base_url, key): (&'a str, &'a str),
        model: &'a str,
    ) -> chat::Service<'a> {
        chat::Service {
            name: engine.facts().name,
            base_url,
            key,
            model,
            attribution: engine.attribution(),
            thinking: engine.thinking(self.config),
        }
    }
}

/// Who makes one text of another.
struct By<'a> {
    engine: Engine,
    model: &'a str,
    effort: &'a str,
    timeout: Duration,
}

impl Real<'_> {
    fn edit_within(
        &self,
        timeout: Duration,
        text: &str,
        rules: &str,
        stop: &Stop,
    ) -> Result<String, Error> {
        let editing = &self.config.editing;
        let by = By {
            engine: editing.engine,
            model: editing.model(editing.engine),
            effort: &editing.effort,
            timeout,
        };
        let hint = prompts::dictation_hint(editing.prompt.trim().is_empty());
        self.rewrite(&by, text, rules, &hint, stop)
    }

    fn rewrite(
        &self,
        by: &By,
        text: &str,
        rules: &str,
        hint: &str,
        stop: &Stop,
    ) -> Result<String, Error> {
        let (engine, model, effort) = (by.engine, by.model, by.effort);
        if let Some(agent) = engine.agent() {
            let ask = Ask {
                timeout: by.timeout,
                ..self.ask(model, effort, stop)
            };
            return agent.edit(text, rules, hint, &ask).map_err(from_agent);
        }
        if engine == Engine::Llama {
            let lease = self.lease(Kind::Llama, model)?;
            let address = format!("{}/v1", lease.url);
            return self
                .chat(engine, (&address, ""), model)
                .edit(text, rules, hint, effort, stop);
        }
        if !engine.facts().edits {
            return Err(Error::new(format!("{} cannot edit.", engine.facts().name)));
        }
        let (address, key) = self.service(engine)?;
        self.chat(engine, (&address, &key), model)
            .edit(text, rules, hint, effort, stop)
    }

    /// Who says when something was said: the engine that listens, or else
    /// whisper on this machine, if it is here.
    fn with_times(&self) -> Option<Engine> {
        let engine = self.config.hearing.engine;
        if engine
            .timing_model(self.config.hearing.model(engine))
            .is_some()
        {
            return Some(engine);
        }
        ready::missing(Engine::Whisper, true, self.config, self.store.dir())
            .is_none()
            .then_some(Engine::Whisper)
    }
}

/// Files and meetings. They can wait, and are asked for again when the moment
/// was bad.
impl Ears for Real<'_> {
    fn lines(&self, sound: &Sound, hint: &str, stop: &Stop) -> Result<Vec<Line>, Error> {
        let language = self.config.language.as_str();
        let engine = self
            .with_times()
            .ok_or_else(|| Error::new("No engine here says when something was said."))?;
        let model = self.config.hearing.model(engine);
        let model = engine.timing_model(model).unwrap_or(model);
        if engine == Engine::Whisper {
            let lease = self.lease(Kind::Whisper, model)?;
            let ear = Ear::Local {
                url: &lease.url,
                short: self.config.local.short_audio,
            };
            return hear::lines(ear, sound, language, hint, stop);
        }
        let (address, key) = self.service(engine)?;
        let ear = Ear::Service {
            engine,
            base_url: &address,
            key: &key,
            model,
        };
        self.patiently(stop, || hear::lines(ear, sound, language, hint, stop))
    }

    fn words(&self, sound: &Sound, hint: &str, stop: &Stop) -> Result<String, Error> {
        let engine = self.config.hearing.engine;
        let language = self.config.language.as_str();
        let heard = self.patiently(stop, || self.hear(engine, sound, language, hint, "", stop));
        match heard {
            // A film has its silent minutes.
            Err(why) if why.message == hear::NOTHING => Ok(String::new()),
            heard => heard,
        }
    }

    fn gives_times(&self) -> bool {
        self.with_times().is_some()
    }

    fn voices(&self, sound: &Sound, hint: &str, stop: &Stop) -> Result<Vec<(Line, String)>, Error> {
        let engine = self.config.hearing.engine;
        let model = engine
            .speaker_model(self.config.hearing.model(engine))
            .ok_or_else(|| Error::new("This engine cannot tell speakers apart."))?;
        let (address, key) = self.service(engine)?;
        let ear = Ear::Service {
            engine,
            base_url: &address,
            key: &key,
            model,
        };
        let language = self.config.language.as_str();
        self.patiently(stop, || hear::voices(ear, sound, language, hint, stop))
    }

    fn tells_speakers(&self) -> bool {
        let engine = self.config.hearing.engine;
        engine
            .speaker_model(self.config.hearing.model(engine))
            .is_some()
    }

    fn edit(&self, text: &str, rules: &str, stop: &Stop) -> Result<String, Error> {
        self.patiently(stop, || self.edit_within(LONG_TIMEOUT, text, rules, stop))
    }
}

impl Real<'_> {
    fn patiently<T>(&self, stop: &Stop, ask: impl Fn() -> Result<T, Error>) -> Result<T, Error> {
        for seconds in WAITS {
            match ask() {
                Err(why) if why.retry && !why.stopped => {
                    eprintln!("mdikte: {why} Trying again in {seconds} s.");
                    if self.wait(Duration::from_secs(seconds), stop) {
                        return Err(Error::stopped());
                    }
                }
                done => return done,
            }
        }
        ask()
    }
}

impl Secretary for Real<'_> {
    fn minutes(&self, transcript: &str, rules: &str, stop: &Stop) -> Result<String, Error> {
        let settings = &self.config.meetings;
        let by = By {
            engine: settings.engine,
            model: settings.model(),
            effort: &settings.effort,
            timeout: LONG_TIMEOUT,
        };
        self.patiently(stop, || self.rewrite(&by, transcript, rules, "", stop))
    }

    fn name(&self) -> String {
        let settings = &self.config.meetings;
        name(settings.engine, settings.model())
    }
}

fn from_agent(why: agents::Error) -> Error {
    Error {
        stopped: why == agents::Error::Stopped,
        ..Error::new(why.to_string())
    }
}

impl Tools for Real<'_> {
    fn hear(
        &self,
        engine: Engine,
        sound: &Sound,
        language: &str,
        hint: &str,
        rules: &str,
        stop: &Stop,
    ) -> Result<String, Error> {
        let model = self.config.hearing.model(engine);
        match engine {
            Engine::Whisper => {
                let lease = self.lease(Kind::Whisper, model)?;
                let ear = Ear::Local {
                    url: &lease.url,
                    short: self.config.local.short_audio,
                };
                hear::transcribe(ear, sound, language, hint, stop)
            }
            Engine::Antigravity => {
                let ask = self.ask(model, "", stop);
                agents::listen(&sound.wav(), language, hint, rules, &ask).map_err(from_agent)
            }
            Engine::Gemini => {
                let (address, key) = self.service(engine)?;
                self.chat(engine, (&address, &key), model)
                    .listen(sound, language, hint, rules, stop)
            }
            _ if engine.facts().hears => {
                let (address, key) = self.service(engine)?;
                let ear = Ear::Service {
                    engine,
                    base_url: &address,
                    key: &key,
                    model,
                };
                hear::transcribe(ear, sound, language, hint, stop)
            }
            _ => Err(Error::new(format!(
                "{} cannot listen.",
                engine.facts().name
            ))),
        }
    }

    fn edit(&self, text: &str, rules: &str, stop: &Stop) -> Result<String, Error> {
        self.edit_within(AGENT_TIMEOUT, text, rules, stop)
    }

    fn answer(
        &self,
        said: &str,
        purpose: &Purpose,
        stop: &Stop,
        say: &dyn Fn(&str),
    ) -> Result<Answer, Error> {
        let settings = &self.config.assistant;
        let engine = settings.engine;
        let ask = assistant::Ask {
            settings,
            turkish: self.config.language == "tr",
            data: self.store.dir(),
            stop,
            say,
        };
        let answer = |chat: Option<chat::Service>| match purpose {
            Purpose::Question(selected) if !selected.trim().is_empty() => {
                ask.about(said, selected, chat)
            }
            _ => ask.command(said, chat),
        };
        if engine.agent().is_some() {
            return answer(None);
        }
        if engine == Engine::Llama {
            let lease = self.lease(Kind::Llama, settings.model())?;
            let address = format!("{}/v1", lease.url);
            return answer(Some(self.chat(engine, (&address, ""), settings.model())));
        }
        let (address, key) = self.service(engine)?;
        answer(Some(self.chat(engine, (&address, &key), settings.model())))
    }

    fn deliver(&self, text: &str, settings: &Text) -> Result<Delivered, String> {
        deliver::deliver(text, settings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::VecDeque;

    /// Answers from a script, and remembers what it was asked.
    #[derive(Default)]
    struct Fake {
        hears: RefCell<VecDeque<Result<&'static str, Error>>>,
        edits: RefCell<VecDeque<Result<&'static str, Error>>>,
        asked: RefCell<Vec<String>>,
        /// Called off in the middle of a wait.
        impatient: bool,
        window: Option<Delivered>,
    }

    impl Tools for Fake {
        fn hear(
            &self,
            engine: Engine,
            _: &Sound,
            language: &str,
            _: &str,
            rules: &str,
            _: &Stop,
        ) -> Result<String, Error> {
            let rules = if rules.is_empty() { "" } else { " +rules" };
            let asked = format!("hear {} {language}{rules}", engine.id());
            self.asked.borrow_mut().push(asked);
            self.hears.borrow_mut().pop_front().unwrap().map(Into::into)
        }

        fn edit(&self, text: &str, _: &str, _: &Stop) -> Result<String, Error> {
            self.asked.borrow_mut().push(format!("edit {text}"));
            self.edits.borrow_mut().pop_front().unwrap().map(Into::into)
        }

        fn answer(
            &self,
            said: &str,
            purpose: &Purpose,
            _: &Stop,
            _: &dyn Fn(&str),
        ) -> Result<Answer, Error> {
            let asked = format!("{} {said}", purpose.id());
            self.asked.borrow_mut().push(asked);
            let text = self.edits.borrow_mut().pop_front().unwrap()?.into();
            Ok(Answer {
                text,
                ..Answer::default()
            })
        }

        fn deliver(&self, text: &str, settings: &Text) -> Result<Delivered, String> {
            let asked = format!("{:?} {text}", settings.deliver);
            self.asked.borrow_mut().push(asked);
            Ok(self.window.clone().unwrap_or(Delivered::Typed))
        }

        fn wait(&self, time: Duration, _: &Stop) -> bool {
            let asked = format!("wait {}", time.as_secs());
            self.asked.borrow_mut().push(asked);
            self.impatient
        }
    }

    fn busy() -> Error {
        Error {
            retry: true,
            ..Error::new("busy")
        }
    }

    fn spoken_for(seconds: f64) -> Sound {
        let chunks = (seconds / CHUNK_SECONDS) as usize;
        Sound {
            pcm: vec![0; chunks * 2048],
            // Words and the quiet between them.
            levels: (0..chunks)
                .map(|n| if n % 4 == 0 { 0.001 } else { 0.1 })
                .collect(),
        }
    }

    struct Scene {
        _dir: tempfile::TempDir,
        store: Store,
        config: Config,
        job: Job,
        tools: Fake,
    }

    impl Scene {
        fn new(heard: impl IntoIterator<Item = Result<&'static str, Error>>) -> Scene {
            let dir = tempfile::tempdir().unwrap();
            let config = Config {
                language: "tr".into(),
                ..Config::default()
            };
            Scene {
                store: Store::new(dir.path()),
                _dir: dir,
                config,
                job: Job {
                    sound: spoken_for(8.0),
                    ..Job::default()
                },
                tools: Fake {
                    hears: RefCell::new(heard.into_iter().collect()),
                    ..Fake::default()
                },
            }
        }

        fn run(&self) -> Outcome {
            let stop = Stop::default();
            let say = |_: &str| {};
            let (job, config) = (&self.job, &self.config);
            run(job, config, &self.store, &self.tools, &stop, &say)
        }

        fn asked(&self) -> Vec<String> {
            self.tools.asked.borrow().clone()
        }
    }

    #[test]
    fn what_was_said_is_typed_and_kept_in_the_history() {
        let scene = Scene::new([Ok("Merhaba dünya.")]);
        let Outcome::Done { row, delivered } = scene.run() else {
            panic!("no text");
        };
        assert_eq!(delivered, Delivered::Typed);
        assert_eq!(scene.asked(), ["hear whisper tr", "Auto Merhaba dünya."]);
        assert_eq!(scene.store.history(), std::slice::from_ref(&row));
        assert_eq!(row.text, "Merhaba dünya.");
        assert!(row.audio.is_empty() && row.edited_by.is_empty());
    }

    #[test]
    fn a_quiet_room_is_not_sent_to_anybody() {
        let mut scene = Scene::new([]);
        scene.job.sound.levels.fill(0.0005);
        assert!(matches!(scene.run(), Outcome::Nothing(_)));
        assert!(scene.asked().is_empty() && scene.store.history().is_empty());
    }

    #[test]
    fn the_backup_is_asked_when_the_first_engine_fails_for_any_reason() {
        let mut scene = Scene::new([Err(Error::new("not installed")), Ok("Merhaba.")]);
        scene.config.hearing.backup = Some(Engine::Antigravity);
        let Outcome::Done { row, .. } = scene.run() else {
            panic!("no text");
        };
        assert!(row.heard_by.starts_with("antigravity/"));
        assert_eq!(
            scene.asked()[..2],
            ["hear whisper tr", "hear antigravity tr"]
        );
    }

    #[test]
    fn a_bad_moment_is_waited_out_and_a_bad_request_is_not() {
        let scene = Scene::new([Err(busy()), Err(busy()), Ok("Merhaba.")]);
        assert!(matches!(scene.run(), Outcome::Done { .. }));
        assert_eq!(scene.asked()[1], "wait 10");
        assert_eq!(scene.asked()[3], "wait 30");

        let scene = Scene::new([Err(Error::new("bad key"))]);
        assert!(matches!(scene.run(), Outcome::Failed(_)));
        assert_eq!(scene.asked().len(), 1);
    }

    #[test]
    fn a_failure_keeps_the_recording_and_another_try_takes_its_place() {
        let mut scene = Scene::new([Err(busy()), Ok("Merhaba.")]);
        scene.tools.impatient = true;
        assert!(matches!(scene.run(), Outcome::Failed(why) if why.contains("busy")));
        let failed = scene.store.history().remove(0);
        assert_eq!(failed.error, "busy");

        scene.job.sound = scene.store.sound(&failed).unwrap();
        scene.job.again = Some(failed.clone());
        assert!(matches!(scene.run(), Outcome::Done { .. }));
        let rows = scene.store.history();
        assert_eq!((rows.len(), rows[0].at), (1, failed.at));
        assert!(rows[0].error.is_empty());
        assert!(scene.store.sound(&failed).is_err());
    }

    #[test]
    fn an_edit_that_fails_leaves_what_was_heard() {
        let mut scene = Scene::new([Ok("eee merhaba")]);
        scene.config.editing.enabled = true;
        scene.tools.edits = RefCell::new([Err(Error::new("offline"))].into());
        let Outcome::Done { row, .. } = scene.run() else {
            panic!("no text");
        };
        assert_eq!(
            (row.text.as_str(), row.warning.as_str()),
            ("eee merhaba", "offline")
        );
        assert_eq!(scene.asked()[2], "Auto eee merhaba");
    }

    #[test]
    fn a_translation_that_fails_is_copied_and_not_typed() {
        let mut scene = Scene::new([Ok("merhaba")]);
        scene.job.choice.translate_to = "en".into();
        scene.tools.edits = RefCell::new([Err(Error::new("offline"))].into());
        assert!(matches!(scene.run(), Outcome::Done { .. }));
        assert_eq!(scene.asked()[2], "Copy merhaba");
    }

    #[test]
    fn one_question_does_for_hearing_and_editing_by_the_same_model() {
        let mut scene = Scene::new([Ok("Merhaba."), Ok("merhaba")]);
        scene.config.editing.enabled = true;
        scene.config.editing.engine = Engine::Antigravity;
        scene.config.hearing.engine = Engine::Antigravity;
        scene.tools.edits = RefCell::new([Ok("Merhaba.")].into());
        scene.run();
        assert_eq!(
            scene.asked(),
            ["hear antigravity tr +rules", "Auto Merhaba."]
        );
        scene.config.text.spoken_commands = true;
        scene.run();
        assert_eq!(scene.asked()[2..4], ["hear antigravity tr", "edit merhaba"]);
    }

    #[test]
    fn a_window_that_refuses_the_text_is_told_of_in_the_history() {
        let mut scene = Scene::new([Ok("Merhaba.")]);
        scene.tools.window = Some(Delivered::OnlyCopied("no keyboard".into()));
        scene.run();
        let row = scene.store.history().remove(0);
        assert!(row.warning.contains("no keyboard"), "{}", row.warning);
    }

    #[test]
    fn the_stage_names_the_language_and_what_was_picked() {
        let choice = Choice::default();
        assert_eq!(editing_stage(&choice), "Cleaning up…");
        let choice = Choice {
            translate_to: "en".into(),
            ..choice
        }
        .with_length("short")
        .with_formality("formal");
        assert_eq!(
            editing_stage(&choice),
            "Translating into English, keeping it short, in a formal tone…"
        );
    }

    #[test]
    fn a_command_is_answered_and_the_answer_typed() {
        let mut scene = Scene::new([Ok("yarın kaçta kalkıyorum")]);
        scene.job.purpose = Purpose::Command;
        // Neither edited nor translated: it is not the text that counts.
        scene.config.editing.enabled = true;
        scene.job.choice.translate_to = "en".into();
        scene.tools.edits = RefCell::new([Ok("Yedide.")].into());
        let Outcome::Done { row, .. } = scene.run() else {
            panic!("no answer");
        };
        assert_eq!(
            scene.asked(),
            [
                "hear whisper tr",
                "command yarın kaçta kalkıyorum",
                "Auto Yedide."
            ]
        );
        assert_eq!(
            (row.text.as_str(), row.purpose.as_str()),
            ("Yedide.", "command")
        );
        assert_eq!(row.edited_by, "claude/sonnet");
    }

    #[test]
    fn an_answer_about_a_selection_is_shown_and_not_typed() {
        let mut scene = Scene::new([Ok("özetle")]);
        scene.job.purpose = Purpose::Question("uzun metin".into());
        scene.tools.edits = RefCell::new([Ok("Kısa.")].into());
        let Outcome::Answered { answer, .. } = scene.run() else {
            panic!("no answer");
        };
        assert_eq!(answer.text, "Kısa.");
        assert_eq!(scene.asked(), ["hear whisper tr", "question özetle"]);
    }

    #[test]
    fn a_command_nobody_answered_can_be_tried_again() {
        let mut scene = Scene::new([Ok("takvime ekle")]);
        scene.job.purpose = Purpose::Command;
        scene.tools.edits = RefCell::new([Err(Error::new("offline"))].into());
        assert!(matches!(scene.run(), Outcome::Failed(_)));
        let row = scene.store.history().pop().unwrap();
        assert!(!row.audio.is_empty() && row.purpose == "command");
    }
}
