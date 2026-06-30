mod commands;

use clap::{Parser, Subcommand};
use color_eyre::eyre::Result;

#[derive(Parser)]
#[command(name = "omni")]
#[command(version = "0.1.0")]
#[command(about = "Deploy projects to omni.app in one command", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    #[arg(short, long, help = "Use verbose output")]
    verbose: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new omni project in the current directory
    Init {
        #[arg(short, long)]
        name: Option<String>,
        #[arg(short, long, default_value = "node")]
        language: String,
    },
    /// Show information about the current project
    Status,
    /// Log in to the Omni API
    Login {
        #[arg(short, long, help = "API server URL")]
        api: Option<String>,
    },
    /// Deploy the current project
    Deploy,
    /// Log out and remove saved credentials
    Logout,
}

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .init();

    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::Init { name, language }) => {
            commands::init::run(name.as_deref(), language)?;
        }
        Some(Commands::Status) => {
            commands::status::run()?;
        }
        Some(Commands::Login { api }) => {
            commands::login::run(api.clone()).await?;
        }
        Some(Commands::Deploy) => {
            commands::deploy::run().await?;
        }
        Some(Commands::Logout) => {
            commands::logout::run()?;
        }
        None => {
            println!("omni 0.1.0");
            println!("Run `omni --help` for usage information.");
        }
    }

    Ok(())
}
