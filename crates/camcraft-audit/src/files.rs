//! Reading the file that a tool call names. The server is local, but the
//! caller may be a model that a cloud service drives, so a path is limited:
//! a known extension, a size cap and, when `--root` is set, a directory.
//! Provenance: our own design (CamCraftLabs#19 decision file).

use std::path::{Path, PathBuf};

/// The largest file that a tool reads. A catalog project with its cached
/// moves is a few MiB; CamCraft's own line limit is 16 MiB.
pub const MAX_BYTES: u64 = 8 * 1024 * 1024;

/// Where files may be read from.
#[derive(Debug, Clone, Default)]
pub struct Access {
    /// When set, a file must be inside this directory (after symlinks).
    pub root: Option<PathBuf>,
}

impl Access {
    /// The text of `path`, when its extension is one of `extensions`
    /// (lower case, no dot), its size is within [`MAX_BYTES`] and it is
    /// inside the root. The error names the path and the reason only.
    pub fn read(&self, path: &str, extensions: &[&str]) -> Result<String, String> {
        let p = Path::new(path);
        let ext = p
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase);
        if !ext.as_deref().is_some_and(|e| extensions.contains(&e)) {
            return Err(format!(
                "{path}: only files with the extension {} are read",
                extensions.join(", ")
            ));
        }
        let real = p.canonicalize().map_err(|e| format!("{path}: {e}"))?;
        if let Some(root) = &self.root {
            let root = root
                .canonicalize()
                .map_err(|e| format!("root {}: {e}", root.display()))?;
            if !real.starts_with(&root) {
                return Err(format!(
                    "{path}: outside the directory this server may read"
                ));
            }
        }
        let size = std::fs::metadata(&real)
            .map_err(|e| format!("{path}: {e}"))?
            .len();
        if size > MAX_BYTES {
            return Err(format!(
                "{path}: {size} bytes is more than the {MAX_BYTES} that a tool reads"
            ));
        }
        std::fs::read_to_string(&real).map_err(|e| format!("{path}: {e}"))
    }

    /// The directory `path`, canonicalized: it must exist, be a directory
    /// and, when the root is set, be inside it. The error names the path
    /// and the reason only.
    pub fn dir(&self, path: &str) -> Result<PathBuf, String> {
        let real = Path::new(path)
            .canonicalize()
            .map_err(|e| format!("{path}: {e}"))?;
        if !real.is_dir() {
            return Err(format!("{path}: not a directory"));
        }
        if let Some(root) = &self.root {
            let root = root
                .canonicalize()
                .map_err(|e| format!("root {}: {e}", root.display()))?;
            if !real.starts_with(&root) {
                return Err(format!(
                    "{path}: outside the directory this server may read"
                ));
            }
        }
        Ok(real)
    }
}
