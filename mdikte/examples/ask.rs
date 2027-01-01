//! Ask the assistant without a microphone:
//! `ask claude|codex|antigravity TEXT [SELECTED TEXT]`.

use mdikte::config::Config;
use mdikte::dictation::{Purpose, Real, Tools};
use mdikte::engines::Engine;
use mdikte::local::Server;
use mdikte::program::Stop;
use mdikte::store::Store;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [engine, text, selected @ ..] = arguments.as_slice() else {
        return Err("usage: ask ENGINE TEXT [SELECTED TEXT]".into());
    };
    let mut config = Config {
        language: "tr".into(),
        ..Config::default()
    };
    config.assistant.engine = Engine::from_id(engine).ok_or("no such engine")?;
    // A conversation of its own, and not the user's.
    let data = std::env::temp_dir().join("mdikte-ask");
    let server = |name| Server::new(name, None, &data);
    let real = Real {
        config: &config,
        whisper: &server("whisper"),
        llama: &server("llama"),
        store: &Store::new(&data),
    };
    let purpose = match selected.first() {
        Some(selected) => Purpose::Question(selected.clone()),
        None => Purpose::Command,
    };
    let began = std::time::Instant::now();
    let say = |stage: &str| println!("{:5.1} s  {stage}", began.elapsed().as_secs_f64());
    let answer = real.answer(text, &purpose, &Stop::default(), &say)?;
    say(&format!("{answer:?}"));
    Ok(())
}
