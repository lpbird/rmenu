use anyhow::Result;
use colored::Colorize;
use std::path::Path;

use crate::config::Config;
use crate::platform;

/// Apply the configuration: install all menu items to the system
pub fn run(config_path: &Path, dry_run: bool) -> Result<()> {
    let config = Config::load(config_path)?;

    // Validate first
    let warnings = config.validate()?;
    if !warnings.is_empty() {
        for w in &warnings {
            println!("{} {}", "warning:".yellow().bold(), w);
        }
    }

    if config.menus.is_empty() {
        println!("{} No menu items to install.", "info:".blue().bold());
        return Ok(());
    }

    let platform = platform::current_platform();

    if dry_run {
        println!(
            "\n{} Dry run on {} — no changes will be made:\n",
            "rmenu".bold(),
            platform.name().cyan()
        );
    } else {
        // Remove existing items first for a clean apply
        let _ = platform.remove_all(&config.settings.group);
        println!(
            "\n{} Installing {} menu item(s) on {}:\n",
            "rmenu".bold(),
            count_items(&config.menus),
            platform.name().cyan()
        );
    }

    platform.install_all(
        &config.menus,
        &config.settings.group,
        config.settings.submenu,
        dry_run,
    )?;

    if !dry_run {
        println!("\n{}", "Done!".green().bold());
        #[cfg(target_os = "macos")]
        {
            println!("\n  Right-click a file/folder in Finder →");
            println!("  Look under {} or {}", "Quick Actions".bold(), "Services".bold());
            println!(
                "\n  {}",
                "Tip: If items don't appear, try restarting Finder:".dimmed()
            );
            println!("  {}", "  killall Finder".dimmed());
        }
        #[cfg(target_os = "windows")]
        {
            println!("\n  Right-click a file/folder in Explorer to see your new menu items.");
            println!(
                "  {}",
                "Tip: If items don't appear in the new Win11 menu, check 'Show more options'.".dimmed()
            );
        }
    }

    Ok(())
}

/// Count total menu items recursively
fn count_items(items: &[crate::config::MenuItem]) -> usize {
    let mut count = 0;
    for item in items {
        if item.separator {
            continue;
        }
        if item.children.is_empty() {
            count += 1;
        } else {
            count += count_items(&item.children);
        }
    }
    count
}
