use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Credentials {
    pub api_url: String,
    pub token: String,
    pub email: String,
}

fn credentials_path() -> color_eyre::eyre::Result<std::path::PathBuf> {
    let config_dir = dirs::config_dir()
        .ok_or_else(|| color_eyre::eyre::eyre!("Could not find config directory"))?
        .join("omni");
    Ok(config_dir.join("credentials.toml"))
}

pub fn load_credentials() -> color_eyre::eyre::Result<Credentials> {
    let path = credentials_path()?;
    if !path.exists() {
        return Err(color_eyre::eyre::eyre!(
            "Not logged in. Run `omni login` first."
        ));
    }
    let contents = std::fs::read_to_string(&path)?;
    let creds: Credentials = toml::from_str(&contents)?;
    Ok(creds)
}

pub fn save_credentials(creds: &Credentials) -> color_eyre::eyre::Result<()> {
    let path = credentials_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let contents = toml::to_string_pretty(creds)?;
    std::fs::write(&path, contents)?;
    tracing::info!("Credentials saved to {}", path.display());
    Ok(())
}
