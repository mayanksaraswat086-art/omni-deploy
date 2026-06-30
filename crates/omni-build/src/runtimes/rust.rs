use std::path::Path;

use anyhow::Result;

pub fn packages() -> Vec<String> {
    vec!["rust".into(), "cargo".into(), "gcc".into(), "musl-dev".into(), "make".into()]
}

pub fn s6_service(run_command: Option<&str>) -> String {
    let cmd = run_command.unwrap_or("./target/release/app");
    format!(
        r#"#!/bin/execlineb -P

foreground {{
    if {{ cargo build --release }}
}}
{}"#,
        cmd
    )
}

pub async fn build(dir: &Path) -> Result<()> {
    let status = tokio::process::Command::new("cargo")
        .args(["build", "--release"])
        .current_dir(dir)
        .status()
        .await?;
    if !status.success() {
        anyhow::bail!("cargo build failed");
    }
    Ok(())
}

pub fn generate_run_script(_binary: &str) -> String {
    "./target/release/app".into()
}
