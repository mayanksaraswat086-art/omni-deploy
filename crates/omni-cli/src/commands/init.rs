use color_eyre::eyre::{eyre, Result, WrapErr};
use omni_common::config::OmniConfig;
use omni_common::types::Language;

pub fn run(name: Option<&str>, language_str: &str) -> Result<()> {
    let current_dir = std::env::current_dir().wrap_err("Failed to get current directory")?;

    if current_dir.join("omni.toml").exists() {
        return Err(eyre!("omni.toml already exists in this directory. Run `omni status` to see project info."));
    }

    let project_name = match name {
        Some(n) => n.to_string(),
        None => current_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("my-project")
            .to_string(),
    };

    let language = parse_language(language_str)?;

    OmniConfig::create(&current_dir, &project_name, language)
        .wrap_err("Failed to create omni.toml")?;

    println!("✅ Initialized omni project: {project_name}");
    println!("   Language: {language_str}");
    println!("   Config:   {}/omni.toml", current_dir.display());
    println!();
    println!("   Next: Edit your code, then run `omni deploy`");

    Ok(())
}

fn parse_language(s: &str) -> Result<Language> {
    match s.to_lowercase().as_str() {
        "node" | "nodejs" | "node.js" | "javascript" | "js" => Ok(Language::NodeJs),
        "python" | "py" => Ok(Language::Python),
        "rust" | "rs" => Ok(Language::Rust),
        "go" | "golang" => Ok(Language::Go),
        "static" | "html" => Ok(Language::Static),
        "ruby" | "rb" => Ok(Language::Ruby),
        "java" => Ok(Language::Java),
        "generic" => Ok(Language::Generic),
        _ => Err(eyre!("Unknown language: {s}. Supported: node, python, rust, go, static, ruby, java, generic")),
    }
}
