use std::path::Path;

use anyhow::Result;

pub fn packages() -> Vec<String> {
    vec!["python3".into(), "py3-pip".into(), "python3-dev".into()]
}

pub fn s6_service(run_command: Option<&str>) -> String {
    let cmd = run_command.unwrap_or("python3 app.py");
    format!(
        r#"#!/bin/execlineb -P

foreground {{
    if {{ pip install -r requirements.txt }}
}}
{}"#,
        cmd
    )
}

pub async fn install_deps(dir: &Path) -> Result<()> {
    let status = tokio::process::Command::new("pip")
        .args(["install", "-r", "requirements.txt"])
        .current_dir(dir)
        .status()
        .await?;
    if !status.success() {
        anyhow::bail!("pip install failed");
    }
    Ok(())
}

pub async fn build(_dir: &Path) -> Result<()> {
    Ok(())
}

pub fn generate_run_script(entry: &str) -> String {
    format!("python3 {}", entry)
}
