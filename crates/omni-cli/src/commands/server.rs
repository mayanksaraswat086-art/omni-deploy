use std::time::Duration;

use color_eyre::eyre::{Result, WrapErr};

/// Ensure the API server is running at the given URL.
/// If not running, start it as a child process and wait for it to become ready.
pub async fn ensure_server(api_url: &str) -> Result<()> {
    // Check if already running
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(3))
        .build()?;

    match client.get(format!("{}/health", api_url)).send().await {
        Ok(resp) if resp.status().is_success() => {
            tracing::info!("API server already running at {}", api_url);
            return Ok(());
        }
        _ => {
            tracing::info!("API server not running. Starting it now...");
        }
    }

    // Find the workspace root (where Cargo.toml with [workspace] lives)
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::env::current_dir().unwrap());

    // Walk up to find workspace root
    let workspace_root = find_workspace_root(&manifest_dir)
        .or_else(|| find_workspace_root(&std::env::current_dir().unwrap()))
        .ok_or_else(|| color_eyre::eyre::eyre!(
            "Could not find omni-deploy workspace root. Run this command from within the omni-deploy project."
        ))?;

    tracing::info!("Starting API server from {}", workspace_root.display());

    // Set default SQLite DATABASE_URL
    let home = dirs::home_dir().unwrap_or_else(|| std::path::PathBuf::from("."));
    let db_path = format!("sqlite:{}/.omni/omni.db?mode=rwc", home.display());

    // Create .omni directory if needed
    let omni_dir = home.join(".omni");
    std::fs::create_dir_all(&omni_dir)?;

    let mut child = std::process::Command::new("cargo")
        .args(["run", "-p", "omni-api"])
        .env("DATABASE_URL", &db_path)
        .env("JWT_SECRET", "dev-secret")
        .env("RUST_LOG", "omni_api=info")
        .current_dir(&workspace_root)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .wrap_err("Failed to start API server. Make sure cargo is installed.")?;

    // Wait for server to be ready
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(2))
        .build()?;

    let max_retries = 30;
    for i in 0..max_retries {
        tokio::time::sleep(Duration::from_secs(1)).await;
        match client.get(format!("{}/health", api_url)).send().await {
            Ok(resp) if resp.status().is_success() => {
                tracing::info!("API server is ready (attempt {})", i + 1);
                // Detach child process — let it keep running
                let _ = child.id();
                std::mem::forget(child);
                return Ok(());
            }
            _ => {
                if i == max_retries - 1 {
                    let _ = child.kill();
                    return Err(color_eyre::eyre::eyre!(
                        "API server failed to start after {} seconds. Check for errors.",
                        max_retries
                    ));
                }
            }
        }
    }

    Ok(())
}

fn find_workspace_root(start: &std::path::Path) -> Option<std::path::PathBuf> {
    let mut current = Some(start.to_path_buf());
    while let Some(dir) = current {
        let cargo_toml = dir.join("Cargo.toml");
        if cargo_toml.exists() {
            if let Ok(content) = std::fs::read_to_string(&cargo_toml) {
                if content.contains("[workspace]") {
                    return Some(dir);
                }
            }
        }
        current = dir.parent().map(|p| p.to_path_buf());
    }
    None
}
