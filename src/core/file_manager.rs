//! Batch file operations with no silent overwrites.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemMoveResult {
    pub source: PathBuf,
    pub destination: PathBuf,
    pub success: bool,
    pub message: String,
}

/// Moves each selected item into destination. Existing names are never overwritten.
/// A cross-filesystem fallback is supported for regular files; directories return an
/// explicit error instead of risking a partial recursive copy.
pub fn move_items<S: AsRef<Path>>(sources: &[S], destination: impl AsRef<Path>) -> Vec<ItemMoveResult> {
    let destination = destination.as_ref();
    sources.iter().map(|entry| {
        let source = entry.as_ref().to_path_buf();
        let target = destination.join(source.file_name().unwrap_or_default());
        let result = move_one(&source, &target, destination);
        match result {
            Ok(()) => ItemMoveResult { source, destination: target, success: true, message: "Movido com sucesso".into() },
            Err(error) => ItemMoveResult { source, destination: target, success: false, message: error.to_string() },
        }
    }).collect()
}

fn move_one(source: &Path, target: &Path, destination_dir: &Path) -> io::Result<()> {
    if !source.exists() { return Err(io::Error::new(io::ErrorKind::NotFound, "origem não encontrada")); }
    if !destination_dir.is_dir() { return Err(io::Error::new(io::ErrorKind::NotFound, "pasta de destino não encontrada")); }
    if source == target { return Err(io::Error::new(io::ErrorKind::InvalidInput, "origem e destino são iguais")); }
    if target.exists() { return Err(io::Error::new(io::ErrorKind::AlreadyExists, "já existe um item com esse nome no destino")); }

    match fs::rename(source, target) {
        Ok(()) => Ok(()),
        Err(error) if error.raw_os_error() == Some(18) && source.is_file() => {
            fs::copy(source, target)?;
            if let Err(remove_error) = fs::remove_file(source) {
                let _ = fs::remove_file(target);
                return Err(remove_error);
            }
            Ok(())
        }
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refuses_to_overwrite_existing_file() {
        let root = std::env::temp_dir().join(format!("minelaucher-file-test-{}", std::process::id()));
        let src_dir = root.join("src");
        let dst_dir = root.join("dst");
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();
        fs::write(src_dir.join("item.txt"), "new").unwrap();
        fs::write(dst_dir.join("item.txt"), "old").unwrap();
        let result = move_items(&[src_dir.join("item.txt")], &dst_dir);
        assert!(!result[0].success);
        assert_eq!(fs::read_to_string(dst_dir.join("item.txt")).unwrap(), "old");
        let _ = fs::remove_dir_all(root);
    }
}
