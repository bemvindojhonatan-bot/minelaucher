//! Standard Linux paths used by MineLaucher.

use std::path::PathBuf;

/// Directories owned by MineLaucher. No files are created by this module.
#[derive(Debug, Clone)]
pub struct LauncherPaths {
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
}

impl LauncherPaths {
    pub fn discover() -> Self {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));

        let config_home = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"));
        let data_home = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local/share"));
        let cache_home = std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".cache"));

        Self {
            config_dir: config_home.join("minelaucher"),
            data_dir: data_home.join("minelaucher"),
            cache_dir: cache_home.join("minelaucher"),
        }
    }

    /// Creates only MineLaucher's own directories.
    pub fn create_owned_dirs(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.config_dir)?;
        std::fs::create_dir_all(&self.data_dir)?;
        std::fs::create_dir_all(&self.cache_dir)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_end_in_application_directory() {
        let paths = LauncherPaths::discover();
        assert!(paths.config_dir.ends_with("minelaucher"));
        assert!(paths.data_dir.ends_with("minelaucher"));
        assert!(paths.cache_dir.ends_with("minelaucher"));
    }
}
