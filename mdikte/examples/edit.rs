//! Have a text put right by an engine: `edit claude|codex|antigravity|… TEXT [LANGUAGE]`.

use mdikte::config::Config;
use mdikte::dictation::{Real, Tools};
use mdikte::engines::Engine;
use mdikte::local::Server;
use mdikte::program::Stop;
use mdikte::prompts::Cleanup;
use mdikte::store::{Store, default_dir};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [engine, text, rest @ ..] = arguments.as_slice() else {
        return Err("usage: edit ENGINE TEXT [LANGUAGE]".into());
    };
    let mut config = Config::default();
    config.editing.engine = Engine::from_id(engine).ok_or("no such engine")?;
    let data = default_dir();
    let server = |name| Server::new(name, None, &data);
    let real = Real {
        config: &config,
        whisper: &server("whisper"),
        llama: &server("llama"),
        store: &Store::new(&data),
    };
    let rules = Cleanup {
        turkish: rest.first().is_none_or(|language| language == "tr"),
        ..Cleanup::default()
    }
    .prompt();
    let began = std::time::Instant::now();
    let edited = real.edit(text, &rules, &Stop::default())?;
    println!("{:4.1} s  {edited}", began.elapsed().as_secs_f64());
    Ok(())
}
