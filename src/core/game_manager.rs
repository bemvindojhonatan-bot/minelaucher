//! Minecraft environment detection and launch integration.
use std::io;
use std::process::{Child, Command};

use super::installation::{detect_bedrock_environment, BedrockEnvironment, InstallStatus};
use crate::core::installation::BEDROCK_ON_LINUX_ID;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameState {
    Ready,
    NotInstalled,
    DetectionUnavailable(String),
}

#[derive(Debug, Clone)]
pub struct GameManager {
    pub environment: BedrockEnvironment,
}

impl GameManager {
    pub fn detect() -> Self {
        Self { environment: detect_bedrock_environment() }
    }

    pub fn state(&self) -> GameState {
        match &self.environment.status {
            InstallStatus::Detected => GameState::Ready,
            InstallStatus::NotDetected => GameState::NotInstalled,
            InstallStatus::Unknown(reason) => GameState::DetectionUnavailable(reason.clone()),
        }
    }

    /// Starts the already-installed BedrockOnLinux Flatpak. Does not download the game.
    pub fn launch(&self) -> io::Result<Child> {
        if self.environment.flatpak.is_none() {
            return Err(io::Error::new(io::ErrorKind::NotFound,
                "BedrockOnLinux não foi detectado como Flatpak instalado"));
        }
        Command::new("flatpak")
            .args(["run", BEDROCK_ON_LINUX_ID])
            .spawn()
    }

    /// Installation is intentionally not automated until an authorized, supported
    /// distribution channel is selected and its licensing flow is verified.
    pub fn installation_guidance(&self) -> &'static str {
        "Instale o Minecraft por uma fonte oficial compatível e depois abra o BedrockOnLinux. O MineLaucher pode detectar e iniciar a instalação existente."
    }
}
