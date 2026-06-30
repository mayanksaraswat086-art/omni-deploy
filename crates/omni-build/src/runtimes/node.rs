use std::path::Path;

use anyhow::Result;

pub fn packages() -> Vec<String> {
    vec!["nodejs".into(), "npm".into()]
}

pub fn s6_service(run_command: Option<&str>) -> String {
    let cmd = run_command.unwrap_or("node index.js");
    format!(
        r#"#!/bin/execlineb -P

foreground {{
    if {{ npm install }}
    if {{ npm run build }}
}}
{}"#,
        cmd
    )
}

pub async fn install_deps(dir: &Path) -> Result<()> {
    let status = tokio::process::Command::new("npm")
        .args(["install"])
        .current_dir(dir)
        .status()
        .await?;
    if !status.success() {
        anyhow::bail!("npm install failed");
    }
    Ok(())
}

pub async fn build(dir: &Path) -> Result<()> {
    let status = tokio::process::Command::new("npm")
        .args(["run", "build"])
        .current_dir(dir)
        .status()
        .await?;
    if !status.success() {
        anyhow::bail!("npm run build failed");
    }
    Ok(())
}

pub fn generate_run_script(entry: &str) -> String {
    format!("node {}", entry)
}
