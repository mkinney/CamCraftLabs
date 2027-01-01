//! Shared by the build scripts that read files (CamCraftLabs#1633): the one place that opens a
//! folder or a file, and it names each to cargo as it opens it, so no build script can read a
//! catalog and forget to run again when it changes. `crates/plugin-panel/tests/build_inputs.rs`
//! refuses a read beside this file. Provenance: our own code; standard library only.
#![allow(dead_code)] // Not each build script reads both a folder and a file.

use std::error::Error;
use std::path::{Path, PathBuf};

/// Cargo runs the build script again when `path` changes.
fn watch(path: &Path) {
    println!("cargo:rerun-if-changed={}", path.display());
}

/// The entries of the folder `dir`, by name in order, without hidden ones.
pub fn folder(dir: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    watch(dir);
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry?.path();
        let hidden = path
            .file_name()
            .is_none_or(|n| n.to_string_lossy().starts_with('.'));
        if !hidden {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

/// The text of the file `path`.
pub fn text(path: &Path) -> Result<String, Box<dyn Error>> {
    watch(path);
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()).into())
}
