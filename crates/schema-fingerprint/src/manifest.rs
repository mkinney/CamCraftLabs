//! Manifest of the saved-type contract. Our own design (CamCraftLabs#116).

use std::{fs, path::Path};

use serde::Deserialize;

/// The one manifest format this reader writes.
pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub version: u32,
    pub source_roots: Vec<String>,
    pub version_file: String,
    pub fixture_paths: Vec<String>,
    pub fixture_markers: Vec<String>,
    pub replay_path: String,
}

impl Manifest {
    /// Reads and checks one manifest.
    pub fn parse(text: &str) -> Result<Self, String> {
        let manifest: Self = toml::from_str(text).map_err(|e| format!("manifest: {e}"))?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// Reads a manifest from a file.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(&text)
    }

    /// Checks that this reader knows the format and the paths are usable.
    pub fn validate(&self) -> Result<(), String> {
        if self.version != SCHEMA_VERSION {
            return Err(format!(
                "manifest: version {} (this reader knows {SCHEMA_VERSION})",
                self.version
            ));
        }
        if self.source_roots.is_empty() {
            return Err("manifest: source_roots is empty".to_string());
        }
        if self.version_file.trim().is_empty() {
            return Err("manifest: version_file is empty".to_string());
        }
        if self.fixture_paths.is_empty() {
            return Err("manifest: fixture_paths is empty".to_string());
        }
        if self.fixture_paths.iter().any(|path| path.trim().is_empty()) {
            return Err("manifest: fixture_paths contains an empty path".to_string());
        }
        if self.fixture_markers.is_empty() {
            return Err("manifest: fixture_markers is empty".to_string());
        }
        if self.replay_path.trim().is_empty() {
            return Err("manifest: replay_path is empty".to_string());
        }
        Ok(())
    }
}
