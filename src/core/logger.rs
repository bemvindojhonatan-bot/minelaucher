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

/// Redacts common credential fields before a message reaches the log file.
///
/// This is a defensive last line, not a substitute for never logging credentials.
fn redact_sensitive(input: &str) -> String {
    let mut output = input.to_string();
    for key in [
        "access_token", "refresh_token", "client_secret",
        "device_code", "authorization", "id_token",
    ] {
        loop {
            let lower = output.to_ascii_lowercase();
            let Some(index) = lower.find(key) else { break };
            let mut value_start = index + key.len();
            let bytes = output.as_bytes();
            while value_start < bytes.len()
                && matches!(bytes[value_start], b'=' | b':' | b'"' | b' ' | b'\\t')
            {
                value_start += 1;
            }
            if value_start >= bytes.len() {
                break;
            }
            if key == "authorization"
                && output[value_start..].to_ascii_lowercase().starts_with("bearer ")
            {
                value_start += "bearer ".len();
            }
            let tail = &output[value_start..];
            let end_offset = tail.find(|ch: char| {
                ch.is_whitespace() || matches!(ch, '&' | '"' | '\\'' | ',' | '}')
            }).unwrap_or(tail.len());
            if end_offset == 0 {
                break;
            }
            output.replace_range(index..value_start + end_offset, "[REDACTED]");
        }
    }

    loop {
        let lower = output.to_ascii_lowercase();
        let Some(index) = lower.find("bearer ") else { break };
        let value_start = index + "bearer ".len();
        let tail = &output[value_start..];
        let end_offset = tail.find(char::is_whitespace).unwrap_or(tail.len());
        if end_offset == 0 { break; }
        output.replace_range(index..value_start + end_offset, "[REDACTED]");
    }

    output
}

/// Appends one timestamped line. Sensitive credential fields are redacted.
pub fn write_log(path: impl AsRef<Path>, level: LogLevel, message: impl AsRef<str>) -> io::Result<()> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() { create_dir_all(parent)?; }
    let _guard = LOG_LOCK.get_or_init(|| Mutex::new(())).lock()
        .map_err(|_| io::Error::other("logger lock poisoned"))?;
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)
        .unwrap_or_default().as_secs();
    let safe_message = redact_sensitive(message.as_ref());
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(file, "[{timestamp}] [{}] {}", level.as_str(), safe_message)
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

    #[test]
    fn redacts_oauth_tokens_and_authorization_values() {
        let input = "access_token=abc123 refresh_token:xyz789 Authorization: Bearer secret-value";
        let safe = redact_sensitive(input);
        assert!(!safe.contains("abc123"));
        assert!(!safe.contains("xyz789"));
        assert!(!safe.contains("secret-value"));
        assert!(safe.contains("[REDACTED]"));
    }

    #[test]
    fn redacts_json_credential_fields_without_hiding_other_fields() {
        let input = r#"{"access_token":"token-value","device_code":"device-value","status":"pending"}"#;
        let safe = redact_sensitive(input);
        assert!(!safe.contains("token-value"));
        assert!(!safe.contains("device-value"));
        assert!(safe.contains(r#""status":"pending""#));
    }

    #[test]
    fn ordinary_log_messages_remain_unchanged() {
        let input = "Download finished: 100% (42 MB)";
        assert_eq!(redact_sensitive(input), input);
    }
}
