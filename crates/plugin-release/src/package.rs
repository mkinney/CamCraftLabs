//! Makes the release zip from a plugin package folder: `plugin.json` and its
//! component at the top of the zip, hidden files and the top-level `tests/`
//! folder left out (as `plugin check` leaves them out of a folder), and the
//! installer's limits checked before upload: 256 entries, 16 MiB per file and
//! 64 MiB in all (SolidCraft `docs/plugins.md`, Installing, read 2026-12-10).
//! The asset is named `<id>-<version>.zip`, a name the update check accepts
//! (Updates). Original code.

use crate::manifest::{self, Manifest};
use crate::{Error, fail, zip};
use std::fs;
use std::path::Path;

pub const MAX_ENTRIES: usize = 256;
pub const MAX_FILE: usize = 16 * 1024 * 1024;
pub const MAX_TOTAL: usize = 64 * 1024 * 1024;

/// A packaged release.
#[derive(Debug)]
pub struct Package {
    pub manifest: Manifest,
    /// `<id>-<version>.zip`
    pub asset_name: String,
    pub zip: Vec<u8>,
    /// Lower-case hex SHA-256 of `zip`.
    pub sha256: String,
    /// Entry names in zip order.
    pub entries: Vec<String>,
}

fn walk(root: &Path, rel: &str, out: &mut Vec<(String, Vec<u8>)>) -> Result<(), Error> {
    let dir = if rel.is_empty() {
        root.to_path_buf()
    } else {
        root.join(rel)
    };
    let mut names = Vec::new();
    for item in
        fs::read_dir(&dir).map_err(|e| Error(format!("cannot read {}: {e}", dir.display())))?
    {
        let item = item.map_err(|e| Error(format!("cannot read {}: {e}", dir.display())))?;
        let name = item
            .file_name()
            .into_string()
            .map_err(|n| Error(format!("file name {n:?} is not UTF-8")))?;
        names.push(name);
    }
    names.sort();
    for name in names {
        if name.starts_with('.') || (rel.is_empty() && name == "tests") {
            continue;
        }
        let path = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        manifest::check_rel_path(&path)?;
        let full = root.join(&path);
        let meta = fs::symlink_metadata(&full)
            .map_err(|e| Error(format!("cannot read {}: {e}", full.display())))?;
        if meta.file_type().is_symlink() {
            return fail(format!(
                "`{path}` is a link; SolidCraft's installer refuses links"
            ));
        } else if meta.is_dir() {
            walk(root, &path, out)?;
        } else if meta.is_file() {
            if meta.len() > MAX_FILE as u64 {
                return fail(format!(
                    "`{path}` is {} bytes; SolidCraft's installer takes at most {MAX_FILE} per file",
                    meta.len()
                ));
            }
            let data = fs::read(&full).map_err(|e| Error(format!("cannot read {path}: {e}")))?;
            out.push((path, data));
        } else {
            return fail(format!("`{path}` is not a regular file"));
        }
    }
    Ok(())
}

/// Packages `dir` as the release of `tag` in repository `repo` (`owner/repo`).
pub fn package(dir: &Path, tag: &str, repo: &str) -> Result<Package, Error> {
    let mut files = Vec::new();
    walk(dir, "", &mut files)?;
    let Some(pos) = files.iter().position(|(n, _)| n == "plugin.json") else {
        return fail(format!("{} has no plugin.json at its top", dir.display()));
    };
    // plugin.json first, the rest in name order.
    let manifest_entry = files.remove(pos);
    let manifest = manifest::check(&manifest_entry.1, tag, repo)?;
    files.insert(0, manifest_entry);

    if !files.iter().any(|(n, _)| *n == manifest.module) {
        return fail(format!(
            "plugin.json `runtime.module` names `{}`, which is not in the package folder; build the component first",
            manifest.module
        ));
    }
    if files.len() > MAX_ENTRIES {
        return fail(format!(
            "the package has {} files; SolidCraft's installer takes at most {MAX_ENTRIES}",
            files.len()
        ));
    }
    let total: usize = files.iter().map(|(_, d)| d.len()).sum();
    if total > MAX_TOTAL {
        return fail(format!(
            "the package holds {total} bytes; SolidCraft's installer takes at most {MAX_TOTAL}"
        ));
    }
    let bytes = zip::write(&files)?;
    if bytes.len() > MAX_TOTAL {
        return fail(format!(
            "the zip is {} bytes; SolidCraft's installer takes at most {MAX_TOTAL}",
            bytes.len()
        ));
    }
    // Read it back: the same files, byte for byte.
    if zip::read(&bytes)? != files {
        return fail("the zip does not read back as the package folder");
    }
    Ok(Package {
        asset_name: format!("{}-{}.zip", manifest.id, manifest.version),
        sha256: crate::sha256_hex(&bytes),
        entries: files.into_iter().map(|(n, _)| n).collect(),
        manifest,
        zip: bytes,
    })
}
