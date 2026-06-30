use std::io::Write;

use color_eyre::eyre::{Result, WrapErr};
use reqwest::Client;

use super::credentials::{save_credentials, Credentials};

const DEFAULT_API_URL: &str = "http://localhost:3000";

pub async fn run(api_url: Option<String>) -> Result<()> {
    let api_url = api_url.unwrap_or_else(|| DEFAULT_API_URL.to_string());
    let api_url = api_url.trim_end_matches('/').to_string();

    print!("Email: ");
    std::io::stdout().flush()?;
    let mut email = String::new();
    std::io::stdin().read_line(&mut email)?;
    let email = email.trim().to_string();

    print!("Password: ");
    std::io::stdout().flush()?;
    let password = rpassword::read_password()?;

    let client = Client::new();
    let resp = client
        .post(format!("{}/api/auth/login", api_url))
        .json(&serde_json::json!({ "email": email.clone(), "password": password.clone() }))
        .send()
        .await
        .wrap_err("Failed to connect to API server")?;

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
        api_url: api_url.clone(),
        token,
        email: email.clone(),
    };
    save_credentials(&creds)?;

    println!("✓ Logged in as {}", email);
    Ok(())
}
