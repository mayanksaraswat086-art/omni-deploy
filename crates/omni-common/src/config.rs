use crate::errors::{OmniError, Result};
use crate::types::Language;
use serde::{Deserialize, Serialize};
use std::path::Path;

const CONFIG_FILE_NAME: &str = "omni.toml";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OmniConfig {
    pub project: ProjectConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub name: String,
    pub language: Language,
    #[serde(default)]
    pub build_command: Option<String>,
    #[serde(default)]
    pub run_command: Option<String>,
    #[serde(default)]
    pub env: Option<std::collections::HashMap<String, String>>,
    #[serde(default)]
    pub database: DatabaseConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DatabaseConfig {
    #[serde(default)]
    pub postgres: bool,
    #[serde(default)]
    pub redis: bool,
}

impl OmniConfig {
    pub fn load(path: &Path) -> Result<Self> {
        let config_path = path.join(CONFIG_FILE_NAME);
        if !config_path.exists() {
            return Err(OmniError::NotAnOmniProject);
        }
        let content = std::fs::read_to_string(&config_path)?;
        let config: OmniConfig = toml::from_str(&content)?;
        Ok(config)
    }

    pub fn create(path: &Path, name: &str, language: Language) -> Result<Self> {
        let config = OmniConfig {
            project: ProjectConfig {
                name: name.to_string(),
                language,
                build_command: None,
                run_command: None,
                env: None,
                database: DatabaseConfig {
                    postgres: false,
                    redis: false,
                },
            },
        };
        let content = toml::to_string_pretty(&config)?;
        std::fs::write(path.join(CONFIG_FILE_NAME), content)?;
        Ok(config)
    }
}

pub fn find_omni_dir(start: &Path) -> Option<std::path::PathBuf> {
    let mut current = Some(start);
    while let Some(dir) = current {
        if dir.join(CONFIG_FILE_NAME).exists() {
            return Some(dir.to_path_buf());
        }
        current = dir.parent();
    }
    None
}
