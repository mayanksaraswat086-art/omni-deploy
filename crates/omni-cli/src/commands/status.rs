use color_eyre::eyre::{Result, WrapErr};
use omni_common::config::OmniConfig;

pub fn run() -> Result<()> {
    let current_dir = std::env::current_dir().wrap_err("Failed to get current directory")?;

    let config = OmniConfig::load(&current_dir)
        .wrap_err("Not an omni project. Run `omni init` first.")?;

    println!("📦 Project:     {}", config.project.name);
    println!("🔤 Language:    {}", config.project.language);
    println!("🔧 Build cmd:   {}", config.project.build_command.as_deref().unwrap_or("auto"));
    println!("▶️  Run cmd:    {}", config.project.run_command.as_deref().unwrap_or("auto"));
    println!("🗄️  Postgres:   {}", if config.project.database.postgres { "enabled" } else { "disabled" });
    println!("⚡ Redis:      {}", if config.project.database.redis { "enabled" } else { "disabled" });
    println!();
    println!("   Run `omni deploy` to deploy this project.");

    Ok(())
}
