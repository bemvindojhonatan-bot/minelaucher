//! Independent MineLaucher game-state discovery.
//!
//! This module may report an optional legacy installation for diagnostics, but
//! it never starts, delegates to, or requires another launcher.

use super::installation::{detect_bedrock_environment, BedrockEnvironment, InstallStatus};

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
    /// Reads local installation metadata only; it does not launch another app.
    pub fn detect() -> Self {
        Self {
            environment: detect_bedrock_environment(),
        }
    }

    /// Reports whether the optional legacy installation was detected.
    ///
    /// Ready here means only "detected", not "launchable by MineLaucher".
    pub fn state(&self) -> GameState {
        match &self.environment.status {
            InstallStatus::Detected => GameState::Ready,
            InstallStatus::NotDetected => GameState::NotInstalled,
            InstallStatus::Unknown(reason) => GameState::DetectionUnavailable(reason.clone()),
        }
    }

    /// Explains the current independent-installation status without delegating
    /// installation or execution to a third-party launcher.
    pub fn installation_guidance(&self) -> &'static str {
        "O fluxo independente de instalação e inicialização do Minecraft ainda está em desenvolvimento. Use somente uma fonte oficial compatível; o MineLaucher não depende de outro launcher."
    }
}
