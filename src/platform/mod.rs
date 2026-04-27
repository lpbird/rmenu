use anyhow::Result;

use crate::config::MenuItem;

/// Trait that each platform must implement
pub trait Platform {
    /// Install a single menu item into the system
    #[allow(dead_code)]
    fn install_item(&self, item: &MenuItem, group: &str, dry_run: bool) -> Result<()>;

    /// Install all menu items, optionally wrapped in a submenu group
    fn install_all(
        &self,
        items: &[MenuItem],
        group: &str,
        submenu: bool,
        dry_run: bool,
    ) -> Result<()>;

    /// Remove all rmenu-installed menu items
    fn remove_all(&self, group: &str) -> Result<()>;

    /// Remove a specific menu item by name
    fn remove_item(&self, name: &str, group: &str) -> Result<()>;

    /// List all rmenu-installed menu items
    fn list_items(&self, group: &str) -> Result<Vec<String>>;

    /// Get the platform name
    fn name(&self) -> &'static str;
}

#[cfg(target_os = "macos")]
pub mod macos;

#[cfg(target_os = "windows")]
pub mod windows;

/// Get the platform implementation for the current OS
pub fn current_platform() -> Box<dyn Platform> {
    #[cfg(target_os = "macos")]
    {
        Box::new(macos::MacOSPlatform::new())
    }

    #[cfg(target_os = "windows")]
    {
        Box::new(windows::WindowsPlatform::new())
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        panic!("Unsupported platform. rmenu currently supports macOS and Windows only.");
    }
}
