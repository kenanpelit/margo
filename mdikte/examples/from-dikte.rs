//! Print what Dikte's settings become: `from-dikte ~/.config/dikte/config.json`.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os().nth(1).ok_or("a path is missing")?;
    let old = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    print!(
        "{}",
        toml::to_string_pretty(&mdikte::config::Config::from_dikte(&old))?
    );
    Ok(())
}
