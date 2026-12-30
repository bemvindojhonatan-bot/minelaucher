//! Read-only installation discovery. This module never installs or modifies Minecraft.

use std::path::PathBuf;

use crate::platform::linux::{FlatpakApp, LinuxPlatform};

pub const BEDROCK_ON_LINUX_ID: &str = "io.github.wyze3306.BedrockOnLinux";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallStatus {
    Detected,
    NotDetected,
    Unknown(String),
}

#[derive(Debug, Clone)]
pub struct BedrockEnvironment {
    pub status: InstallStatus,
    pub flatpak: Option<FlatpakApp>,
    pub data_dir: Option<PathBuf>,
    pub notes: Vec<String>,
}

pub fn detect_bedrock_environment() -> BedrockEnvironment {
    let platform = LinuxPlatform::default();
    let flatpak = platform.flatpak_info(BEDROCK_ON_LINUX_ID);
    let data_dir = platform
        .home_dir()
        .map(|home| home.join(".var/app").join(BEDROCK_ON_LINUX_ID).join("data"));

    let data_exists = data_dir.as_ref().is_some_and(|path| path.is_dir());

    // A leftover data directory is not proof that the application is installed.
    // Only a successful Flatpak query is treated as a launchable installation.
    let status = if flatpak.is_some() {
        InstallStatus::Detected
    } else if platform.flatpak_available() {
        InstallStatus::NotDetected
    } else {
        InstallStatus::Unknown(
            "Flatpak não está disponível; a detecção ficou incompleta.".to_string(),
        )
    };

    let mut notes = Vec::new();
    if flatpak.is_some() {
        notes.push("BedrockOnLinux foi encontrado como aplicativo Flatpak.".to_string());
    }
    if data_exists {
        notes.push("A pasta de dados do BedrockOnLinux foi encontrada (isso não confirma que o app está instalado).".to_string());
    }
    if notes.is_empty() {
        notes.push("Nenhuma instalação conhecida foi identificada.".to_string());
    }

    BedrockEnvironment {
        status,
        flatpak,
        data_dir: data_dir.filter(|path| path.is_dir()),
        notes,
    }
}
