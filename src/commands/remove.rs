use anyhow::Result;
use colored::Colorize;

use crate::platform;

/// Remove installed menu items
pub fn run(name: Option<&str>, group: &str) -> Result<()> {
    let platform = platform::current_platform();

    println!(
        "\n{} Removing menu items on {}:\n",
        "rmenu".bold(),
        platform.name().cyan()
    );

    match name {
        Some(item_name) => {
            platform.remove_item(item_name, group)?;
        }
        None => {
            platform.remove_all(group)?;
        }
    }

    println!("\n{}", "Done!".green().bold());

    Ok(())
}
