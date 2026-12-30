//! Safe, read-only Linux environment checks.

use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlatpakApp {
    pub app_id: String,
}

#[derive(Debug, Clone, Default)]
pub struct LinuxPlatform;

impl LinuxPlatform {
    pub fn home_dir(&self) -> Option<PathBuf> {
        std::env::var_os("HOME").map(PathBuf::from)
    }

    pub fn flatpak_available(&self) -> bool {
        Command::new("flatpak")
            .arg("--version")
            .output()
            .is_ok_and(|output| output.status.success())
    }

    /// Returns an app only when Flatpak confirms that the exact ID is installed.
    pub fn flatpak_info(&self, app_id: &str) -> Option<FlatpakApp> {
        let output = Command::new("flatpak")
            .args(["info", "--user", app_id])
            .output()
            .or_else(|_| Command::new("flatpak").args(["info", app_id]).output())
            .ok()?;

        output.status.success().then(|| FlatpakApp {
            app_id: app_id.to_string(),
        })
    }

    pub fn desktop_session(&self) -> Option<String> {
        std::env::var("XDG_CURRENT_DESKTOP")
            .ok()
            .filter(|value| !value.trim().is_empty())
    }
}
