//! Read-only detection of the upstream Minecraft Bedrock Linux launcher.
//!
//! This module deliberately does not install, download, authenticate, or launch
//! mcpelauncher. Finding its UI executable is only a prerequisite check; it does
//! not prove that a particular Bedrock release is compatible with the host.

use std::env;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

const UI_EXECUTABLE: &str = "mcpelauncher-ui-qt";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpeLauncherReport {
    pub ui_executable: Option<PathBuf>,
}

impl McpeLauncherReport {
    /// Returns true only when the documented Qt UI entry point is present.
    /// This is not a Minecraft compatibility or license check.
    pub fn is_detected(&self) -> bool {
        self.ui_executable.is_some()
    }

    pub fn format_text(&self) -> String {
        match &self.ui_executable {
            Some(path) => format!(
                "mcpelauncher encontrado: {}\nO executável foi localizado, mas o MineLaucher ainda não validou a compatibilidade com a versão do Bedrock instalada.\nNenhum processo foi iniciado.",
                path.display()
            ),
            None => format!(
                "{UI_EXECUTABLE} não foi encontrado no PATH.\nO MineLaucher ainda não instalou nem iniciou o mcpelauncher."
            ),
        }
    }
}

/// Inspects PATH without executing the candidate binary or changing the host.
pub fn inspect() -> McpeLauncherReport {
    let ui_executable = env::var_os("PATH")
        .and_then(|path| find_executable_in_path(UI_EXECUTABLE, &path));

    McpeLauncherReport { ui_executable }
}

fn find_executable_in_path(name: &str, path: &std::ffi::OsStr) -> Option<PathBuf> {
    env::split_paths(path)
        .map(|directory| directory.join(name))
        .find(|candidate| is_executable_file(candidate))
}

fn is_executable_file(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    #[test]
    fn detects_only_an_executable_ui_entry_point() {
        let base = env::temp_dir().join(format!(
            "minelaucher-mcpe-probe-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&base).unwrap();

        let executable = base.join(UI_EXECUTABLE);
        std::fs::write(&executable, b"test fixture").unwrap();
        let mut permissions = std::fs::metadata(&executable).unwrap().permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&executable, permissions).unwrap();

        let path = env::join_paths([base.as_os_str()]).unwrap();
        assert_eq!(
            find_executable_in_path(UI_EXECUTABLE, &path),
            Some(executable)
        );

        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn ignores_missing_and_non_executable_candidates() {
        assert_eq!(
            find_executable_in_path(UI_EXECUTABLE, OsStr::new("")),
            None
        );

        let base = env::temp_dir().join(format!(
            "minelaucher-mcpe-noexec-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&base).unwrap();
        let candidate = base.join(UI_EXECUTABLE);
        std::fs::write(&candidate, b"not executable").unwrap();

        let path = env::join_paths([base.as_os_str()]).unwrap();
        assert_eq!(find_executable_in_path(UI_EXECUTABLE, &path), None);

        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn report_does_not_claim_game_compatibility() {
        let report = McpeLauncherReport { ui_executable: None };
        let text = report.format_text();
        assert!(text.contains("não instalou nem iniciou"));
        assert!(!text.contains("compatível"));
        assert!(!report.is_detected());
    }
}
