//! Shared by the build scripts of the mold crate and its plugin (CamCraftLabs#1107): makes the
//! sorted tables of `findings::catalog` from `locales/<tag>.json`, so that a language adds a file
//! and no line to a shared list, and no JSON is read at run time (CamCraftLabs#384). The
//! machinability crates have another form of file, without the key of the English: locales.rs.
//!
//! A file is one object: `_language` (the language's own name), `_note` (who translated it), and
//! for each id `{"from": "<key of the English>", "text": "..."}`, with `"reviewed": "<date>"` once
//! a native speaker has read it. A crate that keeps its English in a file too has `en.json`, one flat
//! object of id to text.
//! Provenance: our own code; serde_json is already a dependency of these crates.

use serde_json::Value;
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Writes `LOCALES: &[(tag in lower case, texts)]` and `LANGUAGES: &[(tag, own name)]` to `out`, and
/// `ENGLISH: Entries` when the folder has an `en.json`.
pub fn write(dir: &Path, out: &Path) -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<Result<_, _>>()?;
    files.sort();
    let mut tables =
        String::from("pub const LOCALES: &[(&str, findings::catalog::Entries)] = &[\n");
    let mut english = String::new();
    let mut names = String::from("pub const LANGUAGES: &[(&str, &str)] = &[\n");
    for path in &files {
        let at = path.display();
        println!("cargo:rerun-if-changed={at}");
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            return Err(format!("{at}: not a .json file").into());
        }
        let tag = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let all: BTreeMap<String, Value> = serde_json::from_str(&std::fs::read_to_string(path)?)
            .map_err(|e| format!("{at}: {e}"))?;
        if tag == "en" {
            writeln!(
                english,
                "pub const ENGLISH: findings::catalog::Entries = &["
            )?;
            for (id, text) in &all {
                let text = text.as_str();
                let text = text.ok_or_else(|| format!("{at}: {id} is not a text"))?;
                writeln!(english, "    ({id:?}, {text:?}),")?;
            }
            writeln!(english, "];")?;
            continue;
        }
        let name = all.get("_language").and_then(Value::as_str);
        let name = name.ok_or_else(|| format!("{at}: no _language"))?;
        writeln!(names, "    ({tag:?}, {name:?}),")?;
        writeln!(tables, "    ({:?}, &[", tag.to_ascii_lowercase())?;
        for (id, entry) in all.iter().filter(|(id, _)| !id.starts_with('_')) {
            let text = entry.get("text").and_then(Value::as_str);
            let text = text.ok_or_else(|| format!("{at}: {id} has no text"))?;
            writeln!(tables, "        ({id:?}, {text:?}),")?;
        }
        writeln!(tables, "    ]),")?;
    }
    std::fs::write(out, format!("{english}{tables}];\n{names}];\n"))?;
    Ok(())
}
