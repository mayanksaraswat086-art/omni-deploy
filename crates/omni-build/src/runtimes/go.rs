use std::path::Path;

use anyhow::Result;

pub fn packages() -> Vec<String> {
    vec!["go".into()]
}

pub fn s6_service(run_command: Option<&str>) -> String {
    let cmd = run_command.unwrap_or("./app");
    format!(
        r#"#!/bin/execlineb -P

foreground {{
    if {{ go build -o app }}
}}
{}"#,
        cmd
    )
}

pub async fn build(project_dir: &Path) -> Result<()> {
    let status = tokio::process::Command::new("go")
        .args(["build", "-o", "app", "."])
        .current_dir(project_dir)
        .status()
        .await?;
    if !status.success() {
        anyhow::bail!("Go build failed");
    }
    Ok(())
}

pub async fn install_deps(_dir: &Path) -> Result<()> {
    Ok(())
}

pub fn generate_run_script() -> String {
    r#"#!/bin/sh
cd /app
exec ./app
"#
    .to_string()
}
