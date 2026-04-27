// Windows platform implementation
// This module is only compiled on Windows targets

#[cfg(target_os = "windows")]
use anyhow::{Context, Result};
#[cfg(target_os = "windows")]
use colored::Colorize;
#[cfg(target_os = "windows")]
use std::fs;
#[cfg(target_os = "windows")]
use std::path::PathBuf;
#[cfg(target_os = "windows")]
use winreg::enums::*;
#[cfg(target_os = "windows")]
use winreg::RegKey;

#[cfg(target_os = "windows")]
use crate::config::{Config, MenuItem, Target};
#[cfg(target_os = "windows")]
use crate::platform::Platform;

#[cfg(target_os = "windows")]
const RMENU_PREFIX: &str = "rmenu-";

#[cfg(target_os = "windows")]
pub struct WindowsPlatform {
    scripts_dir: PathBuf,
}

#[cfg(target_os = "windows")]
impl WindowsPlatform {
    pub fn new() -> Self {
        let home = dirs::home_dir().expect("Could not determine home directory");
        Self {
            scripts_dir: home.join(".rmenu").join("scripts"),
        }
    }

    /// Generate a sanitized registry key name from a menu item name
    fn registry_key_name(name: &str) -> String {
        let sanitized = name
            .replace(' ', "")
            .replace('/', "_")
            .replace('\\', "_")
            .replace(':', "_")
            .replace('"', "")
            .replace('\'', "");
        format!("{}{}", RMENU_PREFIX, sanitized)
    }

    /// Get the registry paths based on target type
    fn get_registry_paths(target: &Target) -> Vec<String> {
        match target {
            Target::File => vec![r"Software\Classes\*\shell".to_string()],
            Target::Folder => vec![r"Software\Classes\Directory\shell".to_string()],
            Target::Both => vec![
                r"Software\Classes\*\shell".to_string(),
                r"Software\Classes\Directory\shell".to_string(),
            ],
            Target::Background => {
                vec![r"Software\Classes\Directory\Background\shell".to_string()]
            }
        }
    }

    /// Build a batch script for multi-step actions
    fn build_batch_script(item: &MenuItem) -> Option<String> {
        let actions = Config::get_effective_action(item)?;
        if actions.len() <= 1 {
            return None; // Single command doesn't need a script
        }

        let mut script = String::from("@echo off\r\n");
        script.push_str("setlocal enabledelayedexpansion\r\n\r\n");
        script.push_str("set \"FILEPATH=%~1\"\r\n");
        script.push_str("set \"DIRPATH=%~dp1\"\r\n");
        script.push_str("set \"FILENAME=%~nx1\"\r\n");
        script.push_str("set \"FILESTEM=%~n1\"\r\n");
        script.push_str("set \"FILEEXT=%~x1\"\r\n\r\n");

        for cmd in &actions {
            let batch_cmd = cmd
                .replace("{{path}}", "%FILEPATH%")
                .replace("{{dir}}", "%DIRPATH%")
                .replace("{{name}}", "%FILENAME%")
                .replace("{{stem}}", "%FILESTEM%")
                .replace("{{ext}}", "%FILEEXT%")
                .replace("{{parent}}", "%~dp1..");
            script.push_str(&format!("{}\r\n", batch_cmd));
        }

        Some(script)
    }

    /// Get the command string for a registry entry
    fn get_command_string(item: &MenuItem, script_path: Option<&PathBuf>) -> String {
        if let Some(path) = script_path {
            return format!("cmd /c \"{}\" \"%1\"", path.display());
        }

        let actions = Config::get_effective_action(item);
        match actions {
            Some(cmds) if !cmds.is_empty() => {
                let cmd = &cmds[0];
                let win_cmd = cmd
                    .replace("{{path}}", "%1")
                    .replace("{{dir}}", "%V")
                    .replace("{{name}}", "%1");
                format!("cmd /c {}", win_cmd)
            }
            _ => "cmd /c echo No action defined".to_string(),
        }
    }

    /// Install a single menu item to the registry
    fn install_to_registry(
        &self,
        item: &MenuItem,
        _group: &str,
        dry_run: bool,
    ) -> Result<()> {
        let key_name = Self::registry_key_name(&item.name);
        let reg_paths = Self::get_registry_paths(&item.target);

        // Check if we need a batch script for multi-step actions
        let script_path = if let Some(script_content) = Self::build_batch_script(item) {
            if !dry_run {
                fs::create_dir_all(&self.scripts_dir)?;
                let path = self.scripts_dir.join(format!("{}.bat", key_name));
                fs::write(&path, script_content)?;
                Some(path)
            } else {
                println!(
                    "  {} Would create script: {}/{}.bat",
                    "[dry-run]".yellow(),
                    self.scripts_dir.display(),
                    key_name
                );
                None
            }
        } else {
            None
        };

        let command = Self::get_command_string(item, script_path.as_ref());

        for reg_path in &reg_paths {
            if dry_run {
                println!(
                    "  {} Would add registry key: HKCU\\{}\\{}",
                    "[dry-run]".yellow(),
                    reg_path,
                    key_name
                );
                continue;
            }

            let hkcu = RegKey::predef(HKEY_CURRENT_USER);
            let (shell_key, _) = hkcu
                .create_subkey(format!("{}\\{}", reg_path, key_name))
                .with_context(|| format!("Failed to create registry key: {}", reg_path))?;

            // Set display name
            shell_key
                .set_value("", &item.name)
                .context("Failed to set display name")?;

            // Set icon if provided
            if let Some(ref icon) = item.icon {
                shell_key
                    .set_value("Icon", icon)
                    .context("Failed to set icon")?;
            }

            // Create command subkey
            let (cmd_key, _) = shell_key
                .create_subkey("command")
                .context("Failed to create command subkey")?;
            cmd_key
                .set_value("", &command)
                .context("Failed to set command")?;
        }

        if !dry_run {
            println!("  {} {}", "installed".green(), item.name);
        }

        Ok(())
    }

    /// Recursively install menu items
    fn install_recursive(
        &self,
        items: &[MenuItem],
        group: &str,
        dry_run: bool,
    ) -> Result<()> {
        for item in items {
            if item.separator {
                continue;
            }

            if !item.children.is_empty() {
                // Create parent menu with SubCommands
                let key_name = Self::registry_key_name(&item.name);
                let sub_commands: Vec<String> = item
                    .children
                    .iter()
                    .filter(|c| !c.separator)
                    .map(|c| Self::registry_key_name(&c.name))
                    .collect();

                if !dry_run {
                    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
                    // Install parent under both * and Directory
                    for base_path in &[r"Software\Classes\*\shell", r"Software\Classes\Directory\shell"] {
                        let (parent_key, _) = hkcu
                            .create_subkey(format!("{}\\{}", base_path, key_name))?;
                        parent_key.set_value("", &item.name)?;
                        parent_key.set_value("SubCommands", &sub_commands.join(","))?;
                        if let Some(ref icon) = item.icon {
                            parent_key.set_value("Icon", icon)?;
                        }
                    }
                    println!("  {} {} (submenu)", "installed".green(), item.name);
                } else {
                    println!(
                        "  {} Would create submenu: {} with {} children",
                        "[dry-run]".yellow(),
                        item.name,
                        item.children.len()
                    );
                }

                // Install children
                self.install_recursive(&item.children, group, dry_run)?;
            } else {
                self.install_to_registry(item, group, dry_run)?;
            }
        }
        Ok(())
    }
}

#[cfg(target_os = "windows")]
impl Platform for WindowsPlatform {
    fn install_item(&self, item: &MenuItem, group: &str, dry_run: bool) -> Result<()> {
        self.install_to_registry(item, group, dry_run)
    }

    fn install_all(
        &self,
        items: &[MenuItem],
        group: &str,
        _submenu: bool,
        dry_run: bool,
    ) -> Result<()> {
        self.install_recursive(items, group, dry_run)
    }

    fn remove_all(&self, _group: &str) -> Result<()> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let shell_paths = [
            r"Software\Classes\*\shell",
            r"Software\Classes\Directory\shell",
            r"Software\Classes\Directory\Background\shell",
        ];

        let mut removed = 0;

        for shell_path in &shell_paths {
            if let Ok(shell_key) = hkcu.open_subkey(shell_path) {
                let keys: Vec<String> = shell_key
                    .enum_keys()
                    .filter_map(|k| k.ok())
                    .filter(|k| k.starts_with(RMENU_PREFIX))
                    .collect();

                for key in keys {
                    if let Ok(()) = hkcu.delete_subkey_all(format!("{}\\{}", shell_path, key)) {
                        let display_name = key
                            .trim_start_matches(RMENU_PREFIX)
                            .to_string();
                        println!("  {} {} (from {})", "removed".red(), display_name, shell_path);
                        removed += 1;
                    }
                }
            }
        }

        // Clean up scripts directory
        if self.scripts_dir.exists() {
            if let Ok(entries) = fs::read_dir(&self.scripts_dir) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with(RMENU_PREFIX) {
                        let _ = fs::remove_file(entry.path());
                    }
                }
            }
        }

        if removed == 0 {
            println!("  No rmenu items found to remove.");
        } else {
            println!("\n  Removed {} item(s) total.", removed);
        }

        Ok(())
    }

    fn remove_item(&self, name: &str, _group: &str) -> Result<()> {
        let key_name = Self::registry_key_name(name);
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let shell_paths = [
            r"Software\Classes\*\shell",
            r"Software\Classes\Directory\shell",
            r"Software\Classes\Directory\Background\shell",
        ];

        let mut found = false;
        for shell_path in &shell_paths {
            let full_path = format!("{}\\{}", shell_path, key_name);
            if hkcu.delete_subkey_all(&full_path).is_ok() {
                found = true;
            }
        }

        // Remove script if exists
        let script_path = self.scripts_dir.join(format!("{}.bat", key_name));
        if script_path.exists() {
            let _ = fs::remove_file(script_path);
        }

        if found {
            println!("  {} {}", "removed".red(), name);
        } else {
            println!("  Menu item '{}' not found.", name);
        }

        Ok(())
    }

    fn list_items(&self, _group: &str) -> Result<Vec<String>> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let mut items = Vec::new();

        let shell_paths = [
            r"Software\Classes\*\shell",
            r"Software\Classes\Directory\shell",
            r"Software\Classes\Directory\Background\shell",
        ];

        for shell_path in &shell_paths {
            if let Ok(shell_key) = hkcu.open_subkey(shell_path) {
                for key in shell_key.enum_keys().filter_map(|k| k.ok()) {
                    if key.starts_with(RMENU_PREFIX) {
                        let display_name = key.trim_start_matches(RMENU_PREFIX).to_string();
                        if !items.contains(&display_name) {
                            items.push(display_name);
                        }
                    }
                }
            }
        }

        Ok(items)
    }

    fn name(&self) -> &'static str {
        "Windows"
    }
}
