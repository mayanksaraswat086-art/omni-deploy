use std::path::{Path, PathBuf};

use color_eyre::eyre::{eyre, Result};

/// Backend type for artifact storage.
#[derive(Debug, Clone, PartialEq)]
pub enum StorageBackend {
    Local,
    S3 {
        bucket: String,
        endpoint: String,
        region: String,
        access_key: String,
        secret_key: String,
    },
}

#[derive(Debug, Clone)]
pub struct StorageConfig {
    pub backend: StorageBackend,
    pub local_dir: PathBuf,
}

impl StorageConfig {
    /// Load storage config from environment variables.
    /// Defaults to local filesystem at `/tmp/omni-artifacts/`.
    pub fn from_env() -> Self {
        let backend = match std::env::var("STORAGE_BACKEND").as_deref() {
            Ok("s3") => StorageBackend::S3 {
                bucket: std::env::var("S3_BUCKET").unwrap_or_else(|_| "omni-artifacts".into()),
                endpoint: std::env::var("S3_ENDPOINT").unwrap_or_else(|_| "http://localhost:9000".into()),
                region: std::env::var("S3_REGION").unwrap_or_else(|_| "us-east-1".into()),
                access_key: std::env::var("S3_ACCESS_KEY").unwrap_or_else(|_| "minioadmin".into()),
                secret_key: std::env::var("S3_SECRET_KEY").unwrap_or_else(|_| "minioadmin".into()),
            },
            _ => StorageBackend::Local,
        };

        let local_dir = std::env::var("LOCAL_STORAGE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("/tmp/omni-artifacts"));

        StorageConfig { backend, local_dir }
    }

    /// Upload a file from `local_path` to storage, returning a URL/path.
    pub async fn upload_artifact(&self, key: &str, local_path: &Path) -> Result<String> {
        match &self.backend {
            StorageBackend::Local => {
                let dest = self.local_dir.join(key);
                if let Some(parent) = dest.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::copy(local_path, &dest)?;
                let url = dest.to_string_lossy().to_string();
                tracing::info!("Stored artifact locally at {}", url);
                Ok(url)
            }
            StorageBackend::S3 { bucket, endpoint, region, access_key, secret_key } => {
                let data = std::fs::read(local_path)?;
                let client = reqwest::Client::new();
                let url = format!("{}/{}/{}", endpoint.trim_end_matches('/'), bucket, key);

                let resp = client
                    .put(&url)
                    .header("x-amz-acl", "private")
                    .header("Content-Type", "application/gzip")
                    .basic_auth(access_key, Some(secret_key))
                    .query(&[("region", region)])
                    .body(data)
                    .send()
                    .await
                    .map_err(|e| eyre!("S3 upload failed: {}", e))?;

                let status = resp.status();
                if !status.is_success() {
                    let text = resp.text().await.unwrap_or_default();
                    return Err(eyre!("S3 upload returned {}: {}", status, text));
                }

                tracing::info!("Uploaded artifact to S3: {}", url);
                Ok(url)
            }
        }
    }

    /// Download a file from storage to `local_path`.
    pub async fn download_artifact(&self, key: &str, dest: &Path) -> Result<()> {
        match &self.backend {
            StorageBackend::Local => {
                let src = self.local_dir.join(key);
                if let Some(parent) = dest.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::copy(&src, dest)?;
                tracing::info!("Restored artifact from local storage: {}", src.display());
                Ok(())
            }
            StorageBackend::S3 { bucket, endpoint, .. } => {
                let client = reqwest::Client::new();
                let url = format!("{}/{}/{}", endpoint.trim_end_matches('/'), bucket, key);

                let resp = client
                    .get(&url)
                    .send()
                    .await
                    .map_err(|e| eyre!("S3 download failed: {}", e))?;

                let status = resp.status();
                if !status.is_success() {
                    let text = resp.text().await.unwrap_or_default();
                    return Err(eyre!("S3 download returned {}: {}", status, text));
                }

                let data = resp.bytes().await?;
                if let Some(parent) = dest.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(dest, &data)?;
                tracing::info!("Downloaded artifact from S3: {}", url);
                Ok(())
            }
        }
    }
}
