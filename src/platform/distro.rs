//! Linux distribution and package-manager detection.
//! Detection is read-only and uses /etc/os-release plus executable availability.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackageManager {
    Apt,
    Dnf,
    Yum,
    Pacman,
    Zypper,
    Apk,
    Eopkg,
    Xbps,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinuxDistribution {
    pub id: String,
    pub id_like: Vec<String>,
    pub name: String,
    pub version_id: Option<String>,
    pub available_package_managers: Vec<PackageManager>,
}

impl LinuxDistribution {
    /// Reads standard OS metadata. Returns None if the system does not expose it.
    pub fn detect() -> Option<Self> {
        let raw = fs::read_to_string("/etc/os-release").ok()?;
        let values = parse_os_release(&raw);
        let id = values.get("ID")?.to_lowercase();
        let id_like = values
            .get("ID_LIKE")
            .map(|value| value.split_whitespace().map(str::to_lowercase).collect())
            .unwrap_or_default();
        let name = values
            .get("PRETTY_NAME")
            .or_else(|| values.get("NAME"))
            .cloned()
            .unwrap_or_else(|| id.clone());
        let version_id = values.get("VERSION_ID").cloned();

        let candidates = [
            ("apt-get", PackageManager::Apt),
            ("dnf", PackageManager::Dnf),
            ("yum", PackageManager::Yum),
            ("pacman", PackageManager::Pacman),
            ("zypper", PackageManager::Zypper),
            ("apk", PackageManager::Apk),
            ("eopkg", PackageManager::Eopkg),
            ("xbps-install", PackageManager::Xbps),
        ];
        let available_package_managers = candidates
            .into_iter()
            .filter_map(|(command, manager)| command_available(command).then_some(manager))
            .collect();

        Some(Self { id, id_like, name, version_id, available_package_managers })
    }

    /// True when the detected distribution is Debian-family, including derivatives.
    pub fn is_debian_family(&self) -> bool {
        self.id == "debian"
            || self.id == "ubuntu"
            || self.id_like.iter().any(|id| id == "debian" || id == "ubuntu")
    }

    /// True when the detected distribution is Arch-family, including derivatives.
    pub fn is_arch_family(&self) -> bool {
        self.id == "arch"
            || self.id_like.iter().any(|id| id == "arch")
    }
}

fn command_available(command: &str) -> bool {
    Command::new("sh")
        .args(["-c", "command -v -- \"$1\" >/dev/null 2>&1", "sh", command])
        .status()
        .is_ok_and(|status| status.success())
}

fn parse_os_release(raw: &str) -> HashMap<String, String> {
    raw.lines()
        .filter_map(|line| {
            let (key, value) = line.split_once('=')?;
            let key = key.trim();
            if key.is_empty() || !key.chars().all(|c| c.is_ascii_uppercase() || c == '_') {
                return None;
            }
            let value = value.trim();
            let value = if value.len() >= 2
                && ((value.starts_with('"') && value.ends_with('"'))
                    || (value.starts_with('\'') && value.ends_with('\'')))
            {
                &value[1..value.len() - 1]
            } else {
                value
            };
            Some((key.to_string(), value.to_string()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_os_release_values() {
        let values = parse_os_release("ID=debian\\nPRETTY_NAME=\\\"Debian GNU/Linux\\\"\\nID_LIKE=debian");
        assert_eq!(values.get("ID").map(String::as_str), Some("debian"));
        assert_eq!(values.get("PRETTY_NAME").map(String::as_str), Some("Debian GNU/Linux"));
    }
}
