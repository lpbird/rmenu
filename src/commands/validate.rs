use anyhow::Result;
use colored::Colorize;
use std::path::Path;

use crate::config::Config;

/// Validate a configuration file
pub fn run(config_path: &Path) -> Result<()> {
    println!(
        "\n{} Validating: {}\n",
        "rmenu".bold(),
        config_path.display()
    );

    // Try to load (this checks YAML syntax)
    let config = match Config::load(config_path) {
        Ok(c) => c,
        Err(e) => {
            println!("  {} {}", "error:".red().bold(), e);
            return Ok(());
        }
    };

    println!("  {} YAML syntax is valid", "ok".green());

    // Run semantic validation
    let warnings = config.validate()?;

    if warnings.is_empty() {
        println!("  {} No issues found", "ok".green());
    } else {
        for w in &warnings {
            println!("  {} {}", "warning:".yellow().bold(), w);
        }
    }

    // Summary
    let item_count = count_items_recursive(&config.menus);
    println!(
        "\n  {} menu item(s) defined across {} top-level entries.",
        item_count.to_string().cyan(),
        config.menus.len()
    );

    #[cfg(target_os = "macos")]
    println!("  Platform: {} (Automator Quick Actions)", "macOS".bold());
    #[cfg(target_os = "windows")]
    println!("  Platform: {} (Registry HKCU)", "Windows".bold());

    println!("\n  Run {} to install.", "rmenu apply".cyan());

    Ok(())
}

fn count_items_recursive(items: &[crate::config::MenuItem]) -> usize {
    let mut count = 0;
    for item in items {
        if item.separator {
            continue;
        }
        if item.children.is_empty() {
            count += 1;
        } else {
            count += count_items_recursive(&item.children);
        }
    }
    count
}
