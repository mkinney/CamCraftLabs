//! Shared by the build scripts of the plugins (CamCraftLabs#1633): the `REVIEWED` table, the
//! languages that a native speaker has reviewed in every catalog whose texts the plugin shows. The
//! plugin drops its machine-translation notice for these. inputs.rs opens the files, so a change of
//! any of them makes the table again. Provenance: our own code; serde_json reads the files.

use super::{inputs, review};
use serde_json::Value;
use std::collections::BTreeSet;
use std::error::Error;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Whether the `_note` of the JSON file `path` says that a native speaker reviewed it. A file
/// without a `_note`, or with one that says neither word, is an error.
fn note_of(path: &Path) -> Result<bool, Box<dyn Error>> {
    let at = path.display();
    if path.extension().and_then(|e| e.to_str()) != Some("json") {
        return Err(format!("{at}: not a .json file").into());
    }
    let json: Value =
        serde_json::from_str(&inputs::text(path)?).map_err(|e| format!("{at}: {e}"))?;
    let note = json.get("_note").and_then(Value::as_str);
    let note = note.ok_or_else(|| format!("{at}: no `_note`"))?;
    review::reviewed(note).map_err(|why| format!("{at}: {why}").into())
}

/// The reviewed languages of the catalog folder `dir`, in lower case. A language is one file
/// (`<tag>.json`) or one folder of files (`<tag>/*.json`), and then each of them must say that it
/// was reviewed. English is the source and has no note.
fn languages(dir: &Path) -> Result<BTreeSet<String>, Box<dyn Error>> {
    let mut out = BTreeSet::new();
    for path in inputs::folder(dir)? {
        let tag = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        if tag == "en" {
            continue;
        }
        let files: Vec<PathBuf> = if path.is_dir() {
            inputs::folder(&path)?
        } else {
            vec![path.clone()]
        };
        if files.is_empty() {
            return Err(format!("{}: no .json file", path.display()).into());
        }
        let mut all = true;
        for file in &files {
            // Each file is read, also after one that is not reviewed: each must have its word.
            all &= note_of(file)?;
        }
        if all {
            out.insert(tag.to_ascii_lowercase());
        }
    }
    Ok(out)
}

/// `pub const REVIEWED`: the languages that each folder of `catalogs` says were reviewed.
pub fn table(catalogs: &[PathBuf]) -> Result<String, Box<dyn Error>> {
    let mut common: Option<BTreeSet<String>> = None;
    for dir in catalogs {
        let here = languages(dir)?;
        common = Some(match common {
            Some(before) => before.intersection(&here).cloned().collect(),
            None => here,
        });
    }
    let mut out = String::from("pub const REVIEWED: &[&str] = &[\n");
    for tag in common.ok_or("no catalog folder")? {
        writeln!(out, "    {tag:?},")?;
    }
    out.push_str("];\n");
    Ok(out)
}
