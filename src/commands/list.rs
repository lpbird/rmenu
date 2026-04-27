use anyhow::Result;
use colored::Colorize;

use crate::platform;

/// List all installed rmenu menu items
pub fn run(group: &str) -> Result<()> {
    let platform = platform::current_platform();

    println!(
        "\n{} Installed menu items on {}:\n",
        "rmenu".bold(),
        platform.name().cyan()
    );

    let items = platform.list_items(group)?;

    if items.is_empty() {
        println!("  No rmenu items currently installed.");
        println!(
            "\n  Run {} to install from your config.",
            "rmenu apply".cyan()
        );
    } else {
        for (i, item) in items.iter().enumerate() {
            println!("  {}. {}", (i + 1).to_string().dimmed(), item);
        }
        println!("\n  {} item(s) installed.", items.len());
    }

    Ok(())
}
