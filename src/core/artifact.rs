//! Integrity-gated metadata for downloadable launcher-managed artifacts.
//!
//! This module deliberately does not contain Minecraft URLs or redistribute game
//! files. Callers must obtain metadata from an authorized source and provide a
//! trusted SHA-256 digest before creating a verified download task.

use std::path::PathBuf;

use super::download::DownloadTask;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedArtifact {
    pub id: String,
    pub url: String,
    pub destination: PathBuf,
    pub sha256: String,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ArtifactError {
    #[error("artifact identifier cannot be empty")]
    EmptyId,
    #[error("only HTTPS artifact URLs are accepted")]
    HttpsRequired,
    #[error("artifact URL must include a host")]
    MissingHost,
    #[error("SHA-256 must contain exactly 64 hexadecimal characters")]
    InvalidSha256,
    #[error("artifact destination must be an absolute path")]
    DestinationNotAbsolute,
}

impl VerifiedArtifact {
    pub fn new(
        id: impl Into<String>,
        url: impl Into<String>,
        destination: PathBuf,
        sha256: impl Into<String>,
    ) -> Result<Self, ArtifactError> {
        let id = id.into();
        let url = url.into();
        let sha256 = sha256.into();

        if id.trim().is_empty() {
            return Err(ArtifactError::EmptyId);
        }

        let parsed = reqwest::Url::parse(&url).map_err(|_| ArtifactError::HttpsRequired)?;
        if parsed.scheme() != "https" {
            return Err(ArtifactError::HttpsRequired);
        }
        if parsed.host_str().is_none() {
            return Err(ArtifactError::MissingHost);
        }

        if sha256.len() != 64 || !sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(ArtifactError::InvalidSha256);
        }
        if !destination.is_absolute() {
            return Err(ArtifactError::DestinationNotAbsolute);
        }

        Ok(Self {
            id,
            url,
            destination,
            sha256: sha256.to_ascii_lowercase(),
        })
    }

    /// Converts trusted metadata into a download task whose result is checksum-gated.
    pub fn into_download_task(self) -> DownloadTask {
        DownloadTask {
            url: self.url,
            destination: self.destination,
            sha256: Some(self.sha256),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid() -> VerifiedArtifact {
        VerifiedArtifact::new(
            "umu-runtime",
            "https://downloads.example.org/runtime.tar.zst",
            PathBuf::from("/tmp/minelaucher/runtime.tar.zst"),
            "a".repeat(64),
        )
        .unwrap()
    }

    #[test]
    fn accepts_https_with_sha256_and_absolute_destination() {
        let artifact = valid();
        assert_eq!(artifact.id, "umu-runtime");
        assert_eq!(artifact.sha256, "a".repeat(64));
        assert!(artifact.into_download_task().sha256.is_some());
    }

    #[test]
    fn rejects_http_and_non_web_schemes() {
        assert_eq!(
            VerifiedArtifact::new(
                "runtime",
                "http://example.org/runtime",
                PathBuf::from("/tmp/runtime"),
                "a".repeat(64),
            )
            .unwrap_err(),
            ArtifactError::HttpsRequired
        );
        assert_eq!(
            VerifiedArtifact::new(
                "runtime",
                "file:///etc/passwd",
                PathBuf::from("/tmp/runtime"),
                "a".repeat(64),
            )
            .unwrap_err(),
            ArtifactError::HttpsRequired
        );
    }

    #[test]
    fn rejects_missing_or_malformed_integrity_metadata() {
        assert_eq!(
            VerifiedArtifact::new(
                "runtime",
                "https://example.org/runtime",
                PathBuf::from("/tmp/runtime"),
                "not-a-hash",
            )
            .unwrap_err(),
            ArtifactError::InvalidSha256
        );
    }

    #[test]
    fn rejects_relative_destinations_and_empty_ids() {
        assert_eq!(
            VerifiedArtifact::new(
                " ",
                "https://example.org/runtime",
                PathBuf::from("/tmp/runtime"),
                "a".repeat(64),
            )
            .unwrap_err(),
            ArtifactError::EmptyId
        );
        assert_eq!(
            VerifiedArtifact::new(
                "runtime",
                "https://example.org/runtime",
                PathBuf::from("runtime"),
                "a".repeat(64),
            )
            .unwrap_err(),
            ArtifactError::DestinationNotAbsolute
        );
    }
}
