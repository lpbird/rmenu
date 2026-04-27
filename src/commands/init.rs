use anyhow::Result;
use colored::Colorize;
use std::fs;

use crate::config;

/// Generate an example config.yaml at ~/.rmenu/config.yaml
pub fn run(force: bool) -> Result<()> {
    let config_path = config::default_config_path();
    let config_dir = config_path.parent().unwrap();

    if config_path.exists() && !force {
        println!(
            "{} Config already exists at: {}",
            "warning:".yellow().bold(),
            config_path.display()
        );
        println!("  Use {} to overwrite.", "--force".bold());
        return Ok(());
    }

    fs::create_dir_all(config_dir)?;
    fs::write(&config_path, default_config())?;

    println!(
        "{} Created config at: {}",
        "success:".green().bold(),
        config_path.display()
    );
    println!("\n  Next steps:");
    println!("  1. Edit the config:  {}", format!("vim {}", config_path.display()).cyan());
    println!("  2. Validate it:      {}", "rmenu validate".cyan());
    println!("  3. Apply to system:  {}", "rmenu apply".cyan());

    Ok(())
}

fn default_config() -> &'static str {
    r##"# rmenu - Cross-platform right-click context menu configuration
# Docs: https://github.com/lpbird/rmenu
#
# Available variables: {{path}} {{dir}} {{name}} {{stem}} {{ext}} {{parent}}
# macOS built-in helper: copy_to_clipboard {{path}}  (works in Automator sandbox)

# Global settings
settings:
  group: "rmenu"
  submenu: false

# Menu items
menus:
  # ===== File Operations =====
  - name: "Copy File Path"
    target: file
    macos: "copy_to_clipboard {{path}}"
    windows: "echo {{path}} | clip"

  - name: "Copy File Name"
    target: file
    macos: "copy_to_clipboard {{name}}"
    windows: "echo {{name}} | clip"

  - name: "Copy Folder Path"
    target: folder
    macos: "copy_to_clipboard {{path}}"
    windows: "echo {{path}} | clip"

  # ===== Open in Editor =====
  - name: "Open in VS Code"
    target: both
    macos: "open -a 'Visual Studio Code' {{path}}"
    windows: "code \"{{path}}\""

  # ===== Terminal + Claude Code combo =====
  - name: "Ghostty + Claude Code"
    target: folder
    macos: "/Applications/Ghostty.app/Contents/MacOS/ghostty -e bash -c \"cd {{path}} && claude\""
    windows: "start ghostty -e cmd /k \"cd /d {{path}} && claude\""

  # ===== Open Terminal Here =====
  - name: "Open Terminal Here"
    target: folder
    macos: "open -a Terminal {{path}}"
    windows: "wt -d \"{{path}}\""

  # ===== Conditional: only for specific file types =====
  # - name: "Run with Node"
  #   target: file
  #   filter: "*.js,*.ts"
  #   action: "node {{path}}"

  # ===== Submenus (nested on Windows, flat on macOS) =====
  # - name: "Git Actions"
  #   children:
  #     - name: "Git Status"
  #       target: folder
  #       action: "cd {{path}} && git status"
  #     - name: "Git Pull"
  #       target: folder
  #       action: "cd {{path}} && git pull"
"##
}
