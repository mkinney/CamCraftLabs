//! Whether a catalog says that a native speaker has reviewed it (CamCraftLabs#1633): the `_note`
//! of every catalog file holds one of the two sentences below, and the build of a plugin reads the
//! mark from it, so the plugin drops its machine-translation notice for a reviewed language. The
//! tests of the catalogs include this file too, so the build and the tests read the same words.
//! Two forms of folder: one JSON file per language (`locales/<tag>.json`), or one folder per
//! language of JSON files (`locales/<tag>/*.json`). Each build script reads one of the two forms,
//! so the other is dead code there. Provenance: our own code.
#![allow(dead_code)]

use serde_json::Value;
use std::error::Error;
use std::path::Path;

/// The word of a catalog that no native speaker has reviewed it.
pub const NOT_REVIEWED: &str = "Not reviewed by a native speaker";
/// The word of a catalog that a native speaker has reviewed it.
pub const REVIEWED: &str = "Reviewed by a native speaker";

/// True when `note` says that a native speaker has reviewed the catalog, false when it says that
/// no one has; an error when it says neither, because a catalog must have a word on the review.
pub fn reviewed(note: &str) -> Result<bool, String> {
    if note.contains(NOT_REVIEWED) {
        Ok(false)
    } else if note.contains(REVIEWED) {
        Ok(true)
    } else {
        Err(format!(
            "the note holds neither `{NOT_REVIEWED}` nor `{REVIEWED}`: {note}"
        ))
    }
}

/// The `_note` of the JSON file `path`: whether it says that a native speaker reviewed it. A file
/// without a `_note`, or with one that says neither word, is an error.
fn note_of(path: &Path) -> Result<bool, Box<dyn Error>> {
    let at = path.display();
    let json: Value = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    let note = json
        .get("_note")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{at}: no `_note`"))?;
    reviewed(note).map_err(|why| format!("{at}: {why}").into())
}

/// The tags of the languages whose catalog file in `dir` says that a native speaker reviewed them:
/// one JSON file per language, in lower case. English (`en.json`) holds no note and is not
/// answered. The other files of the folder are an error, as in the readers of the texts.
pub fn files(dir: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry?.path();
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
        let hidden = name.is_none_or(|n| n.starts_with('.'));
        if hidden {
            continue;
        }
        let at = path.display();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            return Err(format!("{at}: not a .json file").into());
        }
        let tag = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        if tag == "en" {
            continue;
        }
        if note_of(&path)? {
            out.push(tag.to_ascii_lowercase());
        }
    }
    out.sort();
    Ok(out)
}

/// The tags of the languages whose whole catalog folder in `dir` says that a native speaker
/// reviewed them: one folder per language of JSON files, in lower case. A language is reviewed only
/// when every file of its folder says it was; a file without a word on the review is an error.
pub fn folders(dir: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry?.path();
        let hidden = path
            .file_name()
            .is_none_or(|n| n.to_string_lossy().starts_with('.'));
        if hidden || !path.is_dir() {
            continue;
        }
        let tag = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let mut all = true;
        for file in std::fs::read_dir(&path).map_err(|e| format!("{}: {e}", path.display()))? {
            let file = file?.path();
            if file.extension().and_then(|e| e.to_str()) != Some("json") {
                return Err(format!("{}: not a .json file", file.display()).into());
            }
            if !note_of(&file)? {
                all = false;
            }
        }
        if all {
            out.push(tag);
        }
    }
    out.sort();
    Ok(out)
}
