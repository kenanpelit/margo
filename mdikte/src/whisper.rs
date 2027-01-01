//! Finding whisper.cpp's server and its model on this machine.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use margo_fs::{path, xdg};

use crate::config::Local;
use crate::local::HEARING_PATH;

const PROGRAM: &str = "whisper-server";

/// Where programs and models may lie: our own directory, and then Dikte's, so
/// that nobody downloads a gigabyte twice.
fn homes(data: &Path) -> [PathBuf; 2] {
    [data.to_path_buf(), xdg::data_home().join("dikte")]
}

/// The newest `bin/whisper/<version>/<build>/whisper-server` below `home`.
fn downloaded(home: &Path) -> Option<PathBuf> {
    let below = |dir: PathBuf| fs::read_dir(dir).into_iter().flatten().flatten();
    below(home.join("bin/whisper"))
        .flat_map(|version| below(version.path()))
        .map(|build| build.path().join(PROGRAM))
        .filter(|program| path::is_executable(program))
        .max_by_key(|program| {
            fs::metadata(program)
                .and_then(|meta| meta.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH)
        })
}

fn program(chosen: &str, homes: &[PathBuf]) -> Result<PathBuf, String> {
    let chosen = chosen.trim();
    if !chosen.is_empty() {
        // The choice wins over whatever else there is, also when it is wrong.
        return path::find_in_path(chosen)
            .or_else(|| Some(PathBuf::from(chosen)).filter(|p| path::is_executable(p)))
            .ok_or_else(|| format!("{chosen} is not a program."));
    }
    path::find_in_path(PROGRAM)
        .or_else(|| homes.iter().find_map(|home| downloaded(home)))
        .ok_or_else(|| {
            "whisper.cpp is not installed. Install the package whisper-cpp, or choose \
             another engine in Settings."
                .to_string()
        })
}

fn model(name: &str, dir: &str, homes: &[PathBuf]) -> Result<PathBuf, String> {
    let name = name.trim();
    let mut places = vec![PathBuf::from(name)];
    if !dir.trim().is_empty() {
        places.extend(["whisper", ""].map(|sub| Path::new(dir.trim()).join(sub).join(name)));
    }
    places.extend(
        homes
            .iter()
            .map(|home| home.join("models/whisper").join(name)),
    );
    places
        .into_iter()
        .find(|place| place.is_absolute() && place.is_file())
        .ok_or_else(|| format!("The whisper model {name} is not on this machine."))
}

/// The command line of the server for these settings. `data` is mdikte's own
/// directory.
pub fn command(settings: &Local, model_name: &str, data: &Path) -> Result<Vec<String>, String> {
    command_in(settings, model_name, &homes(data))
}

fn command_in(
    settings: &Local,
    model_name: &str,
    homes: &[PathBuf],
) -> Result<Vec<String>, String> {
    let program = program(&settings.whisper_program, homes)?;
    let model = model(model_name, &settings.models_dir, homes)?;
    let mut command: Vec<String> = vec![
        program.display().to_string(),
        "-m".into(),
        model.display().to_string(),
    ];
    // "auto" is for a request that names no language. The stock phrases that
    // whisper invents for near silence come from tokens that are no speech,
    // and nobody asked for the likelihood of every language.
    command.extend(
        [
            "--inference-path",
            HEARING_PATH,
            "-l",
            "auto",
            "-sns",
            "-nlp",
        ]
        .map(String::from),
    );
    if settings.threads > 0 {
        command.extend(["-t".into(), settings.threads.to_string()]);
    }
    match settings.device.trim() {
        "cpu" => command.push("-ng".into()),
        "" | "auto" => {}
        number if number.parse::<u32>().is_ok() => {
            command.extend(["-dev".into(), number.into()]);
        }
        other => {
            return Err(format!(
                "There is no device {other}. Choose one in Settings."
            ));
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
        let theirs = install(&homes[1], "v1.9.3");
        assert_eq!(homes.iter().find_map(|h| downloaded(h)), Some(theirs));
        let own = install(&homes[0], "v1.9.3");
        assert_eq!(homes.iter().find_map(|h| downloaded(h)), Some(own));
    }

    #[test]
    fn the_command_line_says_what_was_chosen() {
        let dir = tempfile::tempdir().unwrap();
        let homes = [dir.path().to_path_buf()];
        let program = install(dir.path(), "v1");
        let models = dir.path().join("models/whisper");
        fs::create_dir_all(&models).unwrap();
        fs::write(models.join("m.bin"), "x").unwrap();
        let mut settings = Local {
            whisper_program: program.display().to_string(),
            threads: 4,
            device: "cpu".into(),
            ..Local::default()
        };
        let command = command_in(&settings, "m.bin", &homes).unwrap();
        assert_eq!(command[0], program.display().to_string());
        assert_eq!(command[2], models.join("m.bin").display().to_string());
        assert!(command.ends_with(&["-t".into(), "4".into(), "-ng".into()]));

        let why = command_in(&settings, "other.bin", &homes).unwrap_err();
        assert!(why.contains("other.bin"), "{why}");
        settings.device = "1".into();
        let command = command_in(&settings, "m.bin", &homes).unwrap();
        assert!(command.ends_with(&["-dev".into(), "1".into()]));
        settings.device = "gpu;rm".into();
        assert!(command_in(&settings, "m.bin", &homes).is_err());
        settings.whisper_program = "/no/such/program".into();
        assert!(command_in(&settings, "m.bin", &homes).is_err());
    }
}
