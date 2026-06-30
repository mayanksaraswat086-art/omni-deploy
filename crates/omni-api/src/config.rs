use jsonwebtoken::{DecodingKey, EncodingKey};

/// Centralized configuration for the Omni API server.
/// All values are read from environment variables with sensible dev defaults.
#[derive(Clone)]
pub struct ApiConfig {
    pub database_url: String,
    pub jwt_secret: String,
    pub host: String,
    pub port: u16,
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
}

impl ApiConfig {
    /// Load config from environment variables.
    /// Also loads from `.env` file if present (via `dotenvy`).
    pub fn from_env() -> Self {
        let jwt_secret = std::env::var("JWT_SECRET")
            .unwrap_or_else(|_| "omni-dev-secret-change-in-production".to_string());

        let encoding_key = EncodingKey::from_secret(jwt_secret.as_bytes());
        let decoding_key = DecodingKey::from_secret(jwt_secret.as_bytes());

        ApiConfig {
            database_url: std::env::var("DATABASE_URL")
                .unwrap_or_else(|_| {
                    let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_else(|_| ".".to_string());
                    format!("sqlite:{}/.omni/omni.db?mode=rwc", home)
                }),
            jwt_secret,
            host: std::env::var("API_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: std::env::var("API_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(3000),
            encoding_key,
            decoding_key,
        }
    }

    pub fn encoding_key(&self) -> &EncodingKey {
        &self.encoding_key
    }

    pub fn decoding_key(&self) -> &DecodingKey {
        &self.decoding_key
    }
}
