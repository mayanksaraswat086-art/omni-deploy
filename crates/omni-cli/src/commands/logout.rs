use std::path::PathBuf;

use color_eyre::eyre::{Result, WrapErr};

fn credentials_path() -> Result<PathBuf> {
    let config_dir = dirs::config_dir()
        .ok_or_else(|| color_eyre::eyre::eyre!("Could not find config directory"))?
        .join("omni");
    Ok(config_dir.join("credentials.toml"))
}

pub fn run() -> Result<()> {
    let path = credentials_path()?;
    if !path.exists() {
        println!("Not logged in.");
        return Ok(());
    }
    std::fs::remove_file(&path).wrap_err("Failed to remove credentials file")?;
    println!("✓ Logged out.");
    Ok(())
}
