use thiserror::Error;

#[derive(Error, Debug)]
pub enum OmniError {
    #[error("Config error: {0}")]
    Config(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("TOML parse error: {0}")]
    TomlParse(#[from] toml::de::Error),

    #[error("TOML serialize error: {0}")]
    TomlSerialize(#[from] toml::ser::Error),

    #[error("Not an omni project. Run `omni init` first.")]
    NotAnOmniProject,

    #[error("{0}")]
    Other(String),
}

pub type Result<T> = std::result::Result<T, OmniError>;
