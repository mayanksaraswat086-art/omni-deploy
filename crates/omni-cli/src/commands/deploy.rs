use std::path::Path;

use color_eyre::eyre::{Result, WrapErr};
use indicatif::{ProgressBar, ProgressStyle};
use omni_common::config::OmniConfig;
use reqwest::Client;

use super::credentials::{load_credentials, save_credentials, Credentials};

const API_URL: &str = "http://localhost:3000";

/// Ensure a local dev user exists and save credentials.
async fn ensure_dev_login(client: &Client) -> Result<Credentials> {
    // Try existing credentials
    if let Ok(creds) = load_credentials() {
        return Ok(creds);
    }

    // Register default dev user
    let email = "dev@localhost.com";
    let password = "dev-password";

    let resp = client
        .post(format!("{}/api/auth/register", API_URL))
        .json(&serde_json::json!({ "email": email, "password": password }))
        .send()
        .await
        .wrap_err("Failed to register dev user")?;

    if !resp.status().is_success() && resp.status() != 409 {
        // 409 = already exists, which is fine
        let body: serde_json::Value = resp.json().await.unwrap_or_default();
        let error = body["error"].as_str().unwrap_or("Registration failed");
        // If not "already exists", try login
        if !error.contains("already") && !error.contains("exists") && !error.contains("duplicate") {
            return Err(color_eyre::eyre::eyre!("{}", error));
        }
    }

    // Login
    let resp = client
        .post(format!("{}/api/auth/login", API_URL))
        .json(&serde_json::json!({ "email": email, "password": password }))
        .send()
        .await
        .wrap_err("Failed to login as dev user")?;

    if !resp.status().is_success() {
        let body: serde_json::Value = resp.json().await.unwrap_or_default();
        let error = body["error"].as_str().unwrap_or("Login failed");
        return Err(color_eyre::eyre::eyre!("{}", error));
    }

    let body: serde_json::Value = resp.json().await?;
    let token = body["token"]
        .as_str()
        .ok_or_else(|| color_eyre::eyre::eyre!("No token in response"))?
        .to_string();

    let creds = Credentials {
        api_url: API_URL.to_string(),
        token,
        email: email.to_string(),
    };
    save_credentials(&creds)?;
    tracing::info!("Dev user auto-login successful");

    Ok(creds)
}

pub async fn run() -> Result<()> {
    super::server::ensure_server(API_URL).await?;

    let client = Client::new();
    let creds = ensure_dev_login(&client).await?;

    let current_dir = std::env::current_dir().wrap_err("Failed to get current directory")?;
    let config = OmniConfig::load(&current_dir)
        .wrap_err("Not an omni project. Run `omni init` first.")?;

    println!("📦 Deploying {} ({})", config.project.name, config.project.language);

    let project = find_or_create_project(&client, &creds, &config).await?;
    let project_id = project["id"].as_str().unwrap().to_string();
    let subdomain = project["subdomain"].as_str().unwrap_or(&slug(&config.project.name)).to_string();

    println!("📦 Packaging source code...");
    let tarball_bytes = create_tarball(&current_dir)?;

    let pb = ProgressBar::new(tarball_bytes.len() as u64);
    pb.set_style(
        ProgressStyle::with_template("{msg}\n{bar:40.cyan/blue} {bytes}/{total_bytes} ({eta})")
            .unwrap()
            .progress_chars("##-"),
    );
    pb.set_message("Uploading...");

    let file_part = reqwest::multipart::Part::bytes(tarball_bytes)
        .file_name("source.tar.gz")
        .mime_str("application/gzip")?;
    let form = reqwest::multipart::Form::new().part("file", file_part);

    let deploy_resp = client
        .post(format!("{}/api/projects/{}/deploy", creds.api_url, project_id))
        .header("Authorization", format!("Bearer {}", creds.token))
        .multipart(form)
        .send()
        .await
        .wrap_err("Failed to deploy project")?;

    pb.finish_with_message("✓ Upload complete");

    if !deploy_resp.status().is_success() {
        let body: serde_json::Value = deploy_resp.json().await.unwrap_or_default();
        let error = body["error"].as_str().unwrap_or("Deploy failed");
        return Err(color_eyre::eyre::eyre!("{}", error));
    }

    let body: serde_json::Value = deploy_resp.json().await?;
    let build_id = body["build_id"].as_str().unwrap_or("unknown");

    println!();
    println!("✓ Build queued!");
    println!("  Build ID: {}", build_id);
    println!("  URL:      https://{}.omni.app", subdomain);
    println!();
    println!("  Run `omni status` to check deployment status.");

    Ok(())
}

async fn find_or_create_project(
    client: &Client,
    creds: &Credentials,
    config: &OmniConfig,
) -> Result<serde_json::Value> {
    let list_resp = client
        .get(format!("{}/api/projects", creds.api_url))
        .header("Authorization", format!("Bearer {}", creds.token))
        .send()
        .await
        .wrap_err("Failed to fetch projects")?;

    let projects: Vec<serde_json::Value> = list_resp.json().await?;
    if let Some(p) = projects.iter().find(|p| p["name"].as_str() == Some(&config.project.name)) {
        println!("✓ Found existing project: {}", config.project.name);
        return Ok(p.clone());
    }

    println!("✓ Creating new project: {}", config.project.name);
    let create_resp = client
        .post(format!("{}/api/projects", creds.api_url))
        .header("Authorization", format!("Bearer {}", creds.token))
        .json(&serde_json::json!({
            "name": config.project.name,
            "language": config.project.language,
        }))
        .send()
        .await
        .wrap_err("Failed to create project")?;

    if !create_resp.status().is_success() {
        let body: serde_json::Value = create_resp.json().await.unwrap_or_default();
        let error = body["error"].as_str().unwrap_or("Failed to create project");
        return Err(color_eyre::eyre::eyre!("{}", error));
    }

    let body: serde_json::Value = create_resp.json().await?;
    Ok(body["project"].clone())
}

fn slug(name: &str) -> String {
    name.to_lowercase().replace(' ', "-")
}

fn create_tarball(source_dir: &Path) -> Result<Vec<u8>> {
    let buf = Vec::new();
    let encoder = flate2::write::GzEncoder::new(buf, flate2::Compression::default());
    let mut tar = tar::Builder::new(encoder);

    collect_and_add_files(&mut tar, source_dir, source_dir)?;

    let encoder = tar.into_inner()?;
    let buf = encoder.finish()?;
    Ok(buf)
}

fn collect_and_add_files(
    tar: &mut tar::Builder<flate2::write::GzEncoder<Vec<u8>>>,
    dir: &Path,
    base: &Path,
) -> Result<()> {
    let skip_dirs = [".git", "node_modules", "target", ".omni", "__pycache__", ".DS_Store"];

    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let relative = path.strip_prefix(base).unwrap_or(&path).to_path_buf();

        if relative
            .components()
            .any(|c| skip_dirs.contains(&c.as_os_str().to_string_lossy().as_ref()))
        {
            continue;
        }

        if path.is_dir() {
            collect_and_add_files(tar, &path, base)?;
        } else {
            tar.append_path_with_name(&path, &relative)?;
        }
    }
    Ok(())
}
