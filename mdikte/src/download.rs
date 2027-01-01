//! The whisper models there are to have, and getting one: from the whisper.cpp
//! project's own page, and only kept when every byte is the one expected.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::program::Stop;

const PAGE: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Model {
    pub name: &'static str,
    /// For whom it is.
    pub about: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}

/// The first one is the one to begin with.
pub const MODELS: &[Model] = &[
    Model {
        name: "ggml-large-v3-turbo-q5_0.bin",
        about: "Right for most computers",
        bytes: 574_041_195,
        sha256: "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2",
    },
    Model {
        name: "ggml-large-v3-q5_0.bin",
        about: "A little more exact, and several times slower",
        bytes: 1_081_140_203,
        sha256: "d75795ecff3f83b5faa89d1900604ad8c780abd5739fae406de19f23ecd98ad1",
    },
    Model {
        name: "ggml-large-v3-turbo-q8_0.bin",
        about: "The first one with more detail",
        bytes: 874_188_075,
        sha256: "317eb69c11673c9de1e1f0d459b253999804ec71ac4c23c17ecf5fbe24e259a1",
    },
    Model {
        name: "ggml-small-q5_1.bin",
        about: "For a computer without a graphics chip",
        bytes: 190_085_487,
        sha256: "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
    },
    Model {
        name: "ggml-base-q5_1.bin",
        about: "Very quick, and often wrong",
        bytes: 59_707_625,
        sha256: "422f1ae452ade6f30a004d7e5c6a43195e4433bc370bf23fac9cc591f01a8898",
    },
];

/// One of them by its file name, or by the part that tells it from the others.
pub fn find(name: &str) -> Option<&'static Model> {
    MODELS
        .iter()
        .find(|model| model.name == name || short(model.name) == name)
}

/// `large-v3-turbo-q5_0`
pub fn short(name: &str) -> &str {
    name.trim_start_matches("ggml-").trim_end_matches(".bin")
}

/// Get `model` into the directory for models below `data`. `progress` is told
/// how many bytes are here.
pub fn fetch(
    model: &Model,
    data: &Path,
    stop: &Stop,
    progress: &dyn Fn(u64),
) -> Result<PathBuf, String> {
    fetch_from(PAGE, model, data, stop, progress)
}

fn fetch_from(
    page: &str,
    model: &Model,
    data: &Path,
    stop: &Stop,
    progress: &dyn Fn(u64),
) -> Result<PathBuf, String> {
    let dir = data.join("models").join("whisper");
    let path = dir.join(model.name);
    if path.is_file() {
        return Ok(path);
    }
    fs::create_dir_all(&dir).map_err(|why| format!("{}: {why}", dir.display()))?;
    // Another attempt at the same time writes a file of its own.
    let part = dir.join(format!("{}.{}.part", model.name, std::process::id()));
    let got = load(
        &format!("{page}/{}", model.name),
        model,
        &part,
        stop,
        progress,
    )
    .and_then(|()| fs::rename(&part, &path).map_err(|why| why.to_string()));
    if got.is_err() {
        let _ = fs::remove_file(&part);
    }
    got.map(|()| path)
}

fn load(
    url: &str,
    model: &Model,
    part: &Path,
    stop: &Stop,
    progress: &dyn Fn(u64),
) -> Result<(), String> {
    let failed = |why: String| format!("The model could not be downloaded: {why}");
    let mut body = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(60))
        .build()
        .get(url)
        .call()
        .map_err(|why| failed(why.to_string()))?
        .into_reader();
    let mut file = File::create(part).map_err(|why| failed(why.to_string()))?;
    let mut digest = Sha256::new();
    let mut block = vec![0; 1 << 16];
    let mut here = 0;
    loop {
        if stop.stopped() {
            return Err("The download was stopped.".into());
        }
        let read = body
            .read(&mut block)
            .map_err(|why| failed(why.to_string()))?;
        if read == 0 {
            break;
        }
        here += read as u64;
        if here > model.bytes {
            return Err(failed("it is larger than it should be".into()));
        }
        digest.update(&block[..read]);
        file.write_all(&block[..read])
            .map_err(|why| failed(why.to_string()))?;
        progress(here);
    }
    file.sync_all().map_err(|why| failed(why.to_string()))?;
    let sum: String = digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if sum != model.sha256 {
        return Err(failed("what arrived is not the file expected".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    const SMALL: Model = Model {
        name: "ggml-x.bin",
        about: "",
        bytes: 3,
        // of "abc"
        sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    };

    fn get(answer: &'static str, model: &Model) -> (Result<PathBuf, String>, usize, u64) {
        let dir = tempfile::tempdir().unwrap();
        let (url, _asked) = crate::http::service(200, answer, Duration::ZERO);
        let seen = Cell::new(0);
        let got = fetch_from(&url, model, dir.path(), &Stop::default(), &|n| seen.set(n));
        let files = fs::read_dir(dir.path().join("models/whisper")).unwrap();
        (got, files.count(), seen.get())
    }

    #[test]
    fn a_model_is_kept_only_when_it_is_the_one_expected() {
        let (got, files, seen) = get("abc", &SMALL);
        assert!(got.unwrap().ends_with("models/whisper/ggml-x.bin"));
        assert_eq!((files, seen), (1, 3));
        for wrong in ["abd", "ab", "abcd"] {
            let (got, files, _) = get(wrong, &SMALL);
            assert!(got.is_err() && files == 0, "{wrong}");
        }
    }

    #[test]
    fn a_model_is_found_by_either_name() {
        assert_eq!(find("small-q5_1"), find("ggml-small-q5_1.bin"));
        assert!(find("small").is_none());
        for model in MODELS {
            assert_eq!(model.sha256.len(), 64, "{}", model.name);
        }
    }
}
