//! Lightweight file logger for launcher operations.
use std::fs::{create_dir_all, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

static LOG_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

#[derive(Debug, Clone, Copy)]
pub enum LogLevel { Info, Warn, Error }

impl LogLevel {
    fn as_str(self) -> &'static str {
        match self { Self::Info => "INFO", Self::Warn => "WARN", Self::Error => "ERROR" }
    }
}

/// Appends one timestamped line. Creates the parent directory if needed.
pub fn write_log(path: impl AsRef<Path>, level: LogLevel, message: impl AsRef<str>) -> io::Result<()> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() { create_dir_all(parent)?; }
    let _guard = LOG_LOCK.get_or_init(|| Mutex::new(())).lock()
        .map_err(|_| io::Error::other("logger lock poisoned"))?;
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)
        .unwrap_or_default().as_secs();
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(file, "[{timestamp}] [{}] {}", level.as_str(), message.as_ref())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn levels_have_expected_labels() {
        assert_eq!(LogLevel::Info.as_str(), "INFO");
        assert_eq!(LogLevel::Warn.as_str(), "WARN");
        assert_eq!(LogLevel::Error.as_str(), "ERROR");
    }
}
