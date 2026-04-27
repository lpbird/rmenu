use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::Path;

/// Top-level configuration structure
#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    /// Global settings
    #[serde(default)]
    pub settings: Settings,

    /// Menu items
    #[serde(default)]
    pub menus: Vec<MenuItem>,
}

/// Global settings
#[derive(Debug, Deserialize, Clone)]
pub struct Settings {
    /// Group name for submenu parent
    #[serde(default = "default_group")]
    pub group: String,

    /// Whether to wrap items in a submenu
    #[serde(default)]
    pub submenu: bool,

    /// Optional icon for the group
    #[serde(default)]
    #[allow(dead_code)]
    pub icon: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            group: default_group(),
            submenu: false,
            icon: None,
        }
    }
}

fn default_group() -> String {
    "rmenu".to_string()
}

/// A single menu item
#[derive(Debug, Deserialize, Clone)]
pub struct MenuItem {
    /// Display name of the menu item
    #[serde(default)]
    pub name: String,

    /// Target type: file, folder, both, background
    #[serde(default = "default_target")]
    pub target: Target,

    /// Simple cross-platform action (single command)
    #[serde(default)]
    pub action: Option<String>,

    /// Platform-specific macOS config
    #[serde(default)]
    pub macos: Option<PlatformAction>,

    /// Platform-specific Windows config
    #[serde(default)]
    pub windows: Option<PlatformAction>,

    /// File extension filter (e.g., "*.js,*.ts")
    #[serde(default)]
    pub filter: Option<String>,

    /// Optional icon
    #[serde(default)]
    #[allow(dead_code)]
    pub icon: Option<String>,

    /// Child menu items (for submenus)
    #[serde(default)]
    pub children: Vec<MenuItem>,

    /// Whether this is a separator
    #[serde(default)]
    pub separator: bool,
}

/// Target type for menu items
#[derive(Debug, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    File,
    Folder,
    Both,
    Background,
}

impl Default for Target {
    fn default() -> Self {
        Target::Both
    }
}

fn default_target() -> Target {
    Target::Both
}

/// Platform-specific action configuration.
/// Can be a simple string command or an object with an actions array.
#[derive(Debug, Deserialize, Clone)]
#[serde(untagged)]
pub enum PlatformAction {
    /// Single command string
    Simple(String),
    /// Multiple actions in sequence
    Multi {
        actions: Vec<String>,
    },
}

impl PlatformAction {
    /// Get all actions as a vector of strings
    pub fn to_actions(&self) -> Vec<String> {
        match self {
            PlatformAction::Simple(cmd) => vec![cmd.clone()],
            PlatformAction::Multi { actions } => actions.clone(),
        }
    }

    /// Get as a single combined shell command
    #[allow(dead_code)]
    pub fn to_shell_command(&self) -> String {
        match self {
            PlatformAction::Simple(cmd) => cmd.clone(),
            PlatformAction::Multi { actions } => actions.join(" && "),
        }
    }
}

impl Config {
    /// Load configuration from a YAML file
    pub fn load(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;
        let config: Config = serde_yaml::from_str(&content)
            .with_context(|| format!("Failed to parse config file: {}", path.display()))?;
        Ok(config)
    }

    /// Validate the configuration
    pub fn validate(&self) -> Result<Vec<String>> {
        let mut warnings = Vec::new();

        if self.menus.is_empty() {
            warnings.push("No menu items defined".to_string());
        }

        for (i, item) in self.menus.iter().enumerate() {
            if item.separator {
                continue;
            }

            if item.name.is_empty() {
                warnings.push(format!("Menu item #{} has no name", i + 1));
            }

            // If it's not a parent menu (no children), it needs an action
            if item.children.is_empty()
                && item.action.is_none()
                && item.macos.is_none()
                && item.windows.is_none()
            {
                warnings.push(format!(
                    "Menu item '{}' has no action defined (need 'action', 'macos', or 'windows')",
                    item.name
                ));
            }

            // Validate children recursively
            for (j, child) in item.children.iter().enumerate() {
                if child.name.is_empty() {
                    warnings.push(format!(
                        "Child item #{} of '{}' has no name",
                        j + 1,
                        item.name
                    ));
                }
            }
        }

        Ok(warnings)
    }

    /// Get the effective action for the current platform
    pub fn get_effective_action(item: &MenuItem) -> Option<Vec<String>> {
        // Try platform-specific first
        #[cfg(target_os = "macos")]
        if let Some(ref macos) = item.macos {
            return Some(macos.to_actions());
        }

        #[cfg(target_os = "windows")]
        if let Some(ref windows) = item.windows {
            return Some(windows.to_actions());
        }

        // Fall back to generic action
        if let Some(ref action) = item.action {
            return Some(vec![action.clone()]);
        }

        None
    }
}

/// Get the default config file path: ~/.rmenu/config.yaml
pub fn default_config_path() -> std::path::PathBuf {
    let home = dirs::home_dir().expect("Could not determine home directory");
    home.join(".rmenu").join("config.yaml")
}
