mod commands;
mod config;
mod platform;
mod variables;

use clap::{Parser, Subcommand};
use colored::Colorize;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "rmenu",
    version,
    about = "Cross-platform right-click context menu customization tool",
    long_about = "rmenu lets you define custom right-click context menu items using a simple YAML config file.\nOne config, works on both macOS (Finder) and Windows (Explorer)."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new config file with examples
    Init {
        /// Overwrite existing config
        #[arg(short, long)]
        force: bool,
    },

    /// Validate the configuration file
    Validate {
        /// Path to config file (default: ~/.rmenu/config.yaml)
        #[arg(short, long)]
        config: Option<PathBuf>,
    },

    /// Apply configuration: install menu items to the system
    Apply {
        /// Path to config file (default: ~/.rmenu/config.yaml)
        #[arg(short, long)]
        config: Option<PathBuf>,

        /// Preview changes without applying
        #[arg(long)]
        dry_run: bool,
    },

    /// List installed menu items
    List,

    /// Remove installed menu items
    Remove {
        /// Remove a specific item by name (removes all if omitted)
        name: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Init { force } => commands::init::run(force),

        Commands::Validate { config } => {
            let path = config.unwrap_or_else(config::default_config_path);
            commands::validate::run(&path)
        }

        Commands::Apply { config, dry_run } => {
            let path = config.unwrap_or_else(config::default_config_path);
            commands::apply::run(&path, dry_run)
        }

        Commands::List => {
            // Use default group name
            commands::list::run("rmenu")
        }

        Commands::Remove { name } => {
            commands::remove::run(name.as_deref(), "rmenu")
        }
    };

    if let Err(e) = result {
        eprintln!("\n{} {}", "error:".red().bold(), e);
        // Print chain of causes
        let mut source = e.source();
        while let Some(cause) = source {
            eprintln!("  {} {}", "caused by:".dimmed(), cause);
            source = std::error::Error::source(cause);
        }
        std::process::exit(1);
    }
}
