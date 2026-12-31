//! Launcher-owned storage layout and safe first-run preparation.
//!
//! This module creates directories only inside MineLaucher's XDG data directory.
//! It never downloads, copies, deletes, or modifies Minecraft files.

use std::path::{Path, PathBuf};

use super::paths::LauncherPaths;
use super::runtime::GameEdition;

#[derive(Debug, Clone)]
pub struct StorageLayout {
    pub root: PathBuf,
    pub trial_game: PathBuf,
    pub full_game: PathBuf,
    pub trial_prefix: PathBuf,
    pub full_prefix: PathBuf,
    pub umu_runtime: PathBuf,
    pub proton_runtime: PathBuf,
    pub downloads: PathBuf,
    pub logs: PathBuf,
    pub addons: PathBuf,
}

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("não foi possível preparar {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("o caminho esperado como diretório já existe como outro tipo de arquivo: {0}")]
    NotDirectory(PathBuf),
}

impl StorageLayout {
    pub fn from_paths(paths: &LauncherPaths) -> Self {
        let root = paths.data_dir.clone();
        Self {
            trial_game: root.join("games/trial"),
            full_game: root.join("games/full"),
            trial_prefix: root.join("prefixes/trial"),
            full_prefix: root.join("prefixes/full"),
            umu_runtime: root.join("runtime/umu"),
            proton_runtime: root.join("runtime/proton"),
            downloads: root.join("downloads"),
            logs: root.join("logs"),
            addons: root.join("addons"),
            root,
        }
    }

    /// Creates MineLaucher-owned folders. Existing user files are left untouched.
    pub fn prepare(&self) -> Result<(), StorageError> {
        // Validate each parent before creating children so an existing symlink
        // cannot redirect nested directory creation outside the launcher root.
        let directories = [
            self.root.clone(),
            self.root.join("games"),
            self.root.join("prefixes"),
            self.root.join("runtime"),
            self.trial_game.clone(),
            self.full_game.clone(),
            self.trial_prefix.clone(),
            self.full_prefix.clone(),
            self.umu_runtime.clone(),
            self.proton_runtime.clone(),
            self.downloads.clone(),
            self.logs.clone(),
            self.addons.clone(),
        ];

        for directory in &directories {
            create_owned_directory(directory)?;
        }
        Ok(())
    }

    pub fn game_dir(&self, edition: GameEdition) -> &Path {
        match edition {
            GameEdition::Trial => &self.trial_game,
            GameEdition::Full => &self.full_game,
        }
    }

    pub fn prefix_dir(&self, edition: GameEdition) -> &Path {
        match edition {
            GameEdition::Trial => &self.trial_prefix,
            GameEdition::Full => &self.full_prefix,
        }
    }
}

fn create_owned_directory(path: &Path) -> Result<(), StorageError> {
    match std::fs::create_dir_all(path) {
        Ok(()) => {}
        Err(source) => {
            return Err(StorageError::Io {
                path: path.to_path_buf(),
                source,
            });
        }
    }

    let metadata = std::fs::symlink_metadata(path).map_err(|source| StorageError::Io {
        path: path.to_path_buf(),
        source,
    })?;

    // Refuse symlinks at the final directory component. This prevents a
    // pre-planted link from redirecting launcher writes outside its data tree.
    if !metadata.file_type().is_dir() {
        return Err(StorageError::NotDirectory(path.to_path_buf()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    fn temporary_paths() -> LauncherPaths {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "minelaucher-storage-test-{}-{id}",
            std::process::id()
        ));
        LauncherPaths {
            config_dir: root.join("config"),
            data_dir: root.join("data"),
            cache_dir: root.join("cache"),
        }
    }

    #[test]
    fn prepares_separate_profiles_and_owned_folders() {
        let paths = temporary_paths();
        let layout = StorageLayout::from_paths(&paths);
        layout.prepare().unwrap();

        for directory in [
            &layout.trial_game,
            &layout.full_game,
            &layout.trial_prefix,
            &layout.full_prefix,
            &layout.umu_runtime,
            &layout.proton_runtime,
            &layout.downloads,
            &layout.logs,
            &layout.addons,
        ] {
            assert!(directory.is_dir(), "missing {}", directory.display());
        }
        assert_ne!(layout.game_dir(GameEdition::Trial), layout.game_dir(GameEdition::Full));
        assert_ne!(layout.prefix_dir(GameEdition::Trial), layout.prefix_dir(GameEdition::Full));

        std::fs::remove_dir_all(paths.data_dir.parent().unwrap()).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn refuses_symlinked_managed_parent_directories() {
        use std::os::unix::fs::symlink;

        let paths = temporary_paths();
        let layout = StorageLayout::from_paths(&paths);
        std::fs::create_dir_all(&layout.root).unwrap();

        let outside = paths.data_dir.parent().unwrap().join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        symlink(&outside, layout.root.join("games")).unwrap();

        assert!(matches!(
            layout.prepare(),
            Err(StorageError::NotDirectory(path)) if path == layout.root.join("games")
        ));
        assert!(!outside.join("trial").exists());

        std::fs::remove_dir_all(paths.data_dir.parent().unwrap()).unwrap();
    }

    #[test]
    fn preparation_is_idempotent_and_preserves_existing_files() {
        let paths = temporary_paths();
        let layout = StorageLayout::from_paths(&paths);
        layout.prepare().unwrap();

        let marker = layout.trial_game.join("user-data.txt");
        std::fs::write(&marker, "preserve").unwrap();
        layout.prepare().unwrap();

        assert_eq!(std::fs::read_to_string(&marker).unwrap(), "preserve");
        std::fs::remove_dir_all(paths.data_dir.parent().unwrap()).unwrap();
    }
}
