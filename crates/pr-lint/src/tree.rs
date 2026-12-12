//! Reads the new version of a changed file from the checkout, for diff mode.
//! The paths come from the patch, which can be anyone's text, so a path may
//! only name a file inside the checkout (CamCraftLabs#379). Original design.

use std::path::{Component, Path};

/// The file `path` of the patch as it stands under `root`: `Ok(None)` when it
/// is not there or is not text. An absolute path, a `..` component, or a link
/// that leads out of `root` is an error, and nothing is read.
pub fn read(root: &Path, path: &str) -> Result<Option<String>, String> {
    let inside = Path::new(path)
        .components()
        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir));
    if !inside {
        return Err(outside(path));
    }
    let (Ok(root), Ok(file)) = (root.canonicalize(), root.join(path).canonicalize()) else {
        return Ok(None);
    };
    if !file.starts_with(&root) {
        return Err(outside(path));
    }
    // The resolved path is the one read, not the path that was checked.
    Ok(std::fs::read_to_string(file)
        .ok()
        .filter(|text| !text.contains('\0')))
}

fn outside(path: &str) -> String {
    format!("the patch names `{path}`, which is outside the checkout; it was not read")
}

#[cfg(test)]
#[path = "tree_tests.rs"]
mod tree_tests;
