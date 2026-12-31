//! Concurrent, resumable downloads for MineLaucher.
//!
//! The engine is UI-independent. Call it from a Tokio runtime and forward
//! progress events to the GTK main context in the UI layer.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use futures_util::{stream, StreamExt};
use reqwest::{header, Client, StatusCode, Url};
use sha2::{Digest, Sha256};
use tokio::{
    fs::{self, File, OpenOptions},
    io::AsyncWriteExt,
    sync::Semaphore,
};

#[derive(Debug, Clone)]
pub struct DownloadTask {
    pub url: String,
    pub destination: PathBuf,
    /// Optional expected SHA-256 in hexadecimal form.
    pub sha256: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DownloadConfig {
    /// Maximum number of simultaneous HTTP transfers.
    pub max_concurrent: usize,
}

impl Default for DownloadConfig {
    fn default() -> Self {
        // Keep network, disk and hashing pressure modest on low-memory systems.
        Self { max_concurrent: 2 }
    }
}

#[derive(Debug, Clone)]
pub struct DownloadProgress {
    pub destination: PathBuf,
    pub downloaded: u64,
    pub total: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct DownloadReport {
    pub destination: PathBuf,
    pub bytes: u64,
    pub resumed: bool,
    pub reused_cache: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum DownloadError {
    #[error("invalid download URL: {0}")]
    InvalidUrl(String),
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("file operation failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("server returned HTTP {0}")]
    HttpStatus(StatusCode),
    #[error("SHA-256 mismatch for {path}: expected {expected}, got {actual}")]
    Checksum {
        path: PathBuf,
        expected: String,
        actual: String,
    },
    #[error("download task failed: {0}")]
    Task(String),
}

#[derive(Clone)]
pub struct DownloadManager {
    client: Client,
    config: DownloadConfig,
}

impl DownloadManager {
    pub fn new(config: DownloadConfig) -> Result<Self, reqwest::Error> {
        let client = Client::builder()
            .user_agent(concat!("MineLaucher/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(std::time::Duration::from_secs(15))
            .timeout(std::time::Duration::from_secs(60 * 30))
            .pool_idle_timeout(std::time::Duration::from_secs(90))
            .build()?;

        Ok(Self { client, config })
    }

    /// Downloads tasks concurrently and returns reports in completion order.
    /// Progress is optional; use a bounded channel so a slow UI cannot grow memory use.
    pub async fn download_many(
        &self,
        tasks: Vec<DownloadTask>,
        progress: Option<tokio::sync::mpsc::Sender<DownloadProgress>>,
    ) -> Vec<Result<DownloadReport, DownloadError>> {
        let limit = self.config.max_concurrent.max(1);
        let semaphore = Arc::new(Semaphore::new(limit));

        stream::iter(tasks)
            .map(|task| {
                let manager = self.clone();
                let semaphore = semaphore.clone();
                let progress = progress.clone();

                async move {
                    let _permit = semaphore
                        .acquire_owned()
                        .await
                        .map_err(|error| DownloadError::Task(error.to_string()))?;
                    manager.download_one(task, progress).await
                }
            })
            .buffer_unordered(limit)
            .collect()
            .await
    }

    async fn download_one(
        &self,
        task: DownloadTask,
        progress: Option<tokio::sync::mpsc::Sender<DownloadProgress>>,
    ) -> Result<DownloadReport, DownloadError> {
        let url = parse_download_url(&task.url)?;

        if let Some(parent) = task.destination.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent).await?;
        }

        // A verified existing file is a cache hit.
        if let Some(expected) = task.sha256.as_deref() {
            if task.destination.is_file() {
                let actual = hash_file(&task.destination).await?;
                if actual.eq_ignore_ascii_case(expected) {
                    let bytes = fs::metadata(&task.destination).await?.len();
                    return Ok(DownloadReport {
                        destination: task.destination,
                        bytes,
                        resumed: false,
                        reused_cache: true,
                    });
                }
            }
        }

        let partial = partial_path(&task.destination);
        let existing = match fs::metadata(&partial).await {
            Ok(metadata) => metadata.len(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => 0,
            Err(error) => return Err(error.into()),
        };

        let mut request = self.client.get(url.clone());
        if existing > 0 {
            request = request.header(header::RANGE, format!("bytes={existing}-"));
        }

        let mut response = request.send().await?;
        if existing > 0 {
            let expected_prefix = format!("bytes {existing}-");
            let valid_range = response.status() == StatusCode::PARTIAL_CONTENT
                && response
                    .headers()
                    .get(header::CONTENT_RANGE)
                    .and_then(|value| value.to_str().ok())
                    .is_some_and(|value| value.starts_with(&expected_prefix));

            // Never append unless the server confirms the exact requested offset.
            // Restart from byte zero for ignored or invalid range responses.
            if !valid_range {
                response = self.client.get(url).send().await?;
            }
        }

        if !response.status().is_success() {
            return Err(DownloadError::HttpStatus(response.status()));
        }

        let append = existing > 0 && response.status() == StatusCode::PARTIAL_CONTENT;
        let resumed = append;
        let start_at = if append { existing } else { 0 };

        let total = response
            .content_length()
            .map(|length| length.saturating_add(start_at));

        let mut file = if append {
            OpenOptions::new().append(true).open(&partial).await?
        } else {
            File::create(&partial).await?
        };

        let mut hasher = Sha256::new();
        if append {
            hash_into(&partial, &mut hasher).await?;
        }

        let mut downloaded = start_at;
        let mut body = response.bytes_stream();

        while let Some(chunk) = body.next().await {
            let chunk = chunk?;
            file.write_all(&chunk).await?;
            hasher.update(&chunk);
            downloaded += chunk.len() as u64;

            if let Some(sender) = &progress {
                let _ = sender.try_send(DownloadProgress {
                    destination: task.destination.clone(),
                    downloaded,
                    total,
                });
            }
        }

        file.flush().await?;
        file.sync_all().await?;
        drop(file);

        if let Some(expected) = task.sha256.as_deref() {
            let actual = hex::encode(hasher.finalize());
            if !actual.eq_ignore_ascii_case(expected) {
                let _ = fs::remove_file(&partial).await;
                return Err(DownloadError::Checksum {
                    path: task.destination,
                    expected: expected.to_owned(),
                    actual,
                });
            }
        }

        // Publish only after the complete transfer and checksum validation.
        // On Linux, rename replaces an existing regular file atomically, avoiding
        // a window where the previous valid download has already been deleted.
        fs::rename(&partial, &task.destination).await?;

        Ok(DownloadReport {
            destination: task.destination,
            bytes: downloaded.saturating_sub(start_at),
            resumed,
            reused_cache: false,
        })
    }
}

fn parse_download_url(value: &str) -> Result<Url, DownloadError> {
    let url = Url::parse(value).map_err(|_| DownloadError::InvalidUrl(value.to_owned()))?;
    if !matches!(url.scheme(), "https" | "http") || url.host_str().is_none() {
        return Err(DownloadError::InvalidUrl(value.to_owned()));
    }
    Ok(url)
}

fn partial_path(destination: &Path) -> PathBuf {
    let mut name = destination.as_os_str().to_owned();
    name.push(".part");
    PathBuf::from(name)
}

async fn hash_file(path: &Path) -> Result<String, std::io::Error> {
    let mut hasher = Sha256::new();
    hash_into(path, &mut hasher).await?;
    Ok(hex::encode(hasher.finalize()))
}

async fn hash_into(
    path: &Path,
    hasher: &mut Sha256,
) -> Result<(), std::io::Error> {
    use tokio::io::AsyncReadExt;

    let mut file = File::open(path).await?;
    let mut buffer = vec![0_u8; 64 * 1024];

    loop {
        let read = file.read(&mut buffer).await?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_urls_require_http_or_https_hosts() {
        assert!(parse_download_url("https://example.com/file.zip").is_ok());
        assert!(parse_download_url("http://localhost/file.zip").is_ok());
        assert!(parse_download_url("").is_err());
        assert!(parse_download_url("file:///etc/passwd").is_err());
        assert!(parse_download_url("javascript:alert(1)").is_err());
    }

    #[test]
    fn partial_path_keeps_original_name() {
        assert_eq!(
            partial_path(Path::new("/tmp/archive.zip")),
            PathBuf::from("/tmp/archive.zip.part")
        );
    }

    #[test]
    fn default_parallelism_is_two() {
        assert_eq!(DownloadConfig::default().max_concurrent, 2);
    }
}
