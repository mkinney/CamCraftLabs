//! plugin-release (CamCraftLabs#222): makes a SolidCraft plugin's release zip
//! from its package folder and checks a published GitHub release against the
//! rules SolidCraft's "Install from URL" and update check apply (SolidCraft
//! `docs/plugins.md`, sections Installing and Updates, read 2026-12-10).
//! Original design; no outside code.

pub mod changelog;
pub mod manifest;
pub mod package;
pub mod release;
pub mod version;
pub mod zip;

use std::fmt;

/// An error with a message for the person running the release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// Shorthand for building an [`Error`] result.
pub fn fail<T>(msg: impl Into<String>) -> Result<T, Error> {
    Err(Error(msg.into()))
}

/// Lower-case hex SHA-256 of `bytes`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}
