//! Finding the programs and the models that work on this machine: whisper.cpp
//! for hearing and llama.cpp for editing.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use margo_fs::{path, xdg};

use crate::config::Local;
use crate::local::HEARING_PATH;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Whisper,
    Llama,
}

impl Kind {
    /// Below `bin/` and `models/`, and the program's file name.
    fn names(self) -> (&'static str, &'static str) {
        match self {
            Kind::Whisper => ("whisper", "whisper-server"),
            Kind::Llama => ("llama", "llama-server"),
        }
    }

    fn project(self) -> &'static str {
        match self {
            Kind::Whisper => "whisper.cpp",
            Kind::Llama => "llama.cpp",
        }
    }
}

/// Where programs and models may lie: our own directory, and then Dikte's, so
/// that nobody downloads a gigabyte twice.
fn homes(data: &Path) -> [PathBuf; 2] {
    [data.to_path_buf(), xdg::data_home().join("dikte")]
}

fn below(dir: PathBuf) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
}

/// The newest `bin/<name>/<version>/<build>/<program>` below `home`.
fn downloaded(kind: Kind, home: &Path) -> Option<PathBuf> {
    let (name, program) = kind.names();
    below(home.join("bin").join(name))
        .flat_map(below)
        .map(|build| build.join(program))
        .filter(|program| path::is_executable(program))
        .max_by_key(|program| {
            fs::metadata(program)
                .and_then(|meta| meta.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH)
        })
}

fn program(kind: Kind, settings: &Local, homes: &[PathBuf]) -> Result<PathBuf, String> {
    let chosen = match kind {
        Kind::Whisper => settings.whisper_program.trim(),
        Kind::Llama => settings.llama_program.trim(),
    };
    if !chosen.is_empty() {
        // The choice wins over whatever else there is, also when it is wrong.
        return path::find_in_path(chosen)
            .or_else(|| Some(PathBuf::from(chosen)).filter(|p| path::is_executable(p)))
            .ok_or_else(|| format!("{chosen} is not a program."));
    }
    path::find_in_path(kind.names().1)
        .or_else(|| homes.iter().find_map(|home| downloaded(kind, home)))
        .ok_or_else(|| {
            let project = kind.project();
            format!("{project} is not installed. Install it, or choose another engine.")
        })
}

fn directories(kind: Kind, settings: &Local, homes: &[PathBuf]) -> Vec<PathBuf> {
    let (name, _) = kind.names();
    let mut places = Vec::new();
    let own = settings.models_dir.trim();
    if !own.is_empty() {
        places.extend([Path::new(own).join(name), PathBuf::from(own)]);
    }
    places.extend(homes.iter().map(|home| home.join("models").join(name)));
    places
}

fn model(kind: Kind, name: &str, settings: &Local, homes: &[PathBuf]) -> Result<PathBuf, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("No model is chosen.".into());
    }
    std::iter::once(PathBuf::from(name))
        .chain(
            directories(kind, settings, homes)
                .into_iter()
                .map(|place| place.join(name)),
        )
        .find(|place| place.is_absolute() && place.is_file())
        .ok_or_else(|| format!("The model {name} is not on this machine."))
}

/// The models there are to choose from, by file name.
pub fn installed(kind: Kind, settings: &Local, data: &Path) -> Vec<String> {
    let suffix = match kind {
        Kind::Whisper => "bin",
        Kind::Llama => "gguf",
    };
    let mut names: Vec<String> = directories(kind, settings, &homes(data))
        .into_iter()
        .flat_map(below)
        .filter(|path| path.extension().is_some_and(|s| s == suffix) && path.is_file())
        .filter_map(|path| Some(path.file_name()?.to_str()?.to_string()))
        .collect();
    names.sort();
    names.dedup();
    names
}

/// The command line of the server for these settings. `data` is mdikte's own
/// directory.
pub fn command(
    kind: Kind,
    settings: &Local,
    model_name: &str,
    data: &Path,
) -> Result<Vec<String>, String> {
    command_in(kind, settings, model_name, &homes(data))
}

fn command_in(
    kind: Kind,
    settings: &Local,
    model_name: &str,
    homes: &[PathBuf],
) -> Result<Vec<String>, String> {
    let program = program(kind, settings, homes)?;
    let model = model(kind, model_name, settings, homes)?;
    let mut command: Vec<String> = vec![
        program.display().to_string(),
        "-m".into(),
        model.display().to_string(),
    ];
    let mut add = |words: &[&str]| command.extend(words.iter().map(|word| word.to_string()));
    if settings.threads > 0 {
        add(&["-t", &settings.threads.to_string()]);
    }
    let device = match settings.device.trim() {
        "" | "auto" => None,
        "cpu" => Some("cpu"),
        number if number.parse::<u32>().is_ok() => Some(number),
        other => {
            return Err(format!(
                "There is no device {other}. Choose one in Settings."
            ));
        }
    };
    match kind {
        Kind::Whisper => {
            // "auto" is for a request that names no language. The stock
            // phrases that whisper invents for near silence come from tokens
            // that are no speech, and nobody asked for the likelihood of every
            // language.
            add(&[
                "--inference-path",
                HEARING_PATH,
                "-l",
                "auto",
                "-sns",
                "-nlp",
            ]);
            match device {
                None => {}
                Some("cpu") => add(&["-ng"]),
                Some(number) => add(&["-dev", number]),
            }
        }
        Kind::Llama => {
            add(&["-c", &settings.context.to_string()]);
            let layers = if device == Some("cpu") { "0" } else { "99" };
            add(&["-ngl", layers]);
            if let Some(number) = device.filter(|device| *device != "cpu") {
                add(&["-mg", number]);
            }
        }
    }
    Ok(command)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn install(home: &Path, version: &str) -> PathBuf {
        let path = home
            .join("bin/whisper")
            .join(version)
            .join("x/whisper-server");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        margo_fs::test_program::write(&path, "#!/bin/sh\n").unwrap();
        path
    }

    #[test]
    fn what_dikte_downloaded_is_used_and_ours_comes_first() {
        let dir = tempfile::tempdir().unwrap();
        let homes = [dir.path().join("ours"), dir.path().join("dikte")];
        let find = || homes.iter().find_map(|h| downloaded(Kind::Whisper, h));
        let theirs = install(&homes[1], "v1.9.3");
        assert_eq!(find(), Some(theirs));
        let own = install(&homes[0], "v1.9.3");
        assert_eq!(find(), Some(own));
    }

    #[test]
    fn the_command_line_says_what_was_chosen() {
        let dir = tempfile::tempdir().unwrap();
        let homes = [dir.path().to_path_buf()];
        let program = install(dir.path(), "v1").display().to_string();
        for (sub, name) in [("whisper", "m.bin"), ("llama", "m.gguf")] {
            let models = dir.path().join("models").join(sub);
            fs::create_dir_all(&models).unwrap();
            fs::write(models.join(name), "x").unwrap();
        }
        let mut settings = Local {
            whisper_program: program.clone(),
            llama_program: program.clone(),
            threads: 4,
            device: "cpu".into(),
            ..Local::default()
        };
        let whisper = |s: &Local, model: &str| command_in(Kind::Whisper, s, model, &homes);
        let command = whisper(&settings, "m.bin").unwrap();
        assert_eq!(command[0], program);
        assert!(command[2].ends_with("models/whisper/m.bin"));
        assert!(command.join(" ").contains("-t 4"));
        assert_eq!(command.last().unwrap(), "-ng");
        let command = command_in(Kind::Llama, &settings, "m.gguf", &homes).unwrap();
        assert!(command.ends_with(&["-ngl".into(), "0".into()]));

        let why = whisper(&settings, "other.bin").unwrap_err();
        assert!(why.contains("other.bin"), "{why}");
        assert!(whisper(&settings, " ").is_err());
        settings.device = "1".into();
        let command = whisper(&settings, "m.bin").unwrap();
        assert!(command.ends_with(&["-dev".into(), "1".into()]));
        settings.device = "gpu;rm".into();
        assert!(whisper(&settings, "m.bin").is_err());
        settings.whisper_program = "/no/such/program".into();
        assert!(whisper(&settings, "m.bin").is_err());
    }

    #[test]
    fn the_models_there_are_can_be_listed() {
        let dir = tempfile::tempdir().unwrap();
        let models = dir.path().join("whisper");
        fs::create_dir_all(&models).unwrap();
        for name in ["ggml-b.bin", "ggml-a.bin", "notes.txt", "half.bin.part"] {
            fs::write(models.join(name), "x").unwrap();
        }
        let settings = Local {
            models_dir: dir.path().display().to_string(),
            ..Local::default()
        };
        let found = installed(Kind::Whisper, &settings, &dir.path().join("none"));
        let ours: Vec<&String> = found.iter().filter(|n| n.len() == 10).collect();
        assert_eq!(ours, ["ggml-a.bin", "ggml-b.bin"]);
        assert!(
            !found
                .iter()
                .any(|n| n.ends_with("txt") || n.ends_with("part"))
        );
    }
}
