//! Shared by the build scripts of the mold crate and its plugin (CamCraftLabs#1107): reads the
//! texts of `locales/<tag>.json`, so that a language adds a file and no line to a shared list, and
//! no JSON is read at run time (CamCraftLabs#384); tables.rs or packed.rs makes their tables. The
//! machinability crates have another form of file, without the key of the English: locales.rs.
//!
//! A file is one object: `_language` (the language's own name), `_note` (who translated it), and
//! for each id `{"from": "<key of the English>", "text": "..."}`, with `"reviewed": "<date>"` once
//! a native speaker has read it. A crate that keeps its English in a file too has `en.json`, one flat
//! object of id to text.
//! Provenance: our own code; serde_json is already a dependency of these crates.

use super::inputs;
use serde_json::Value;
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::Write as _;
use std::path::Path;

/// The texts by id of each language, with its tag in lower case.
type Languages = Vec<(String, BTreeMap<String, String>)>;

/// The code of `LANGUAGES: &[(tag, own name)]`, and of `ENGLISH: Entries` when the folder has an
/// `en.json`; and the texts of the other languages.
pub fn read(dir: &Path) -> Result<(String, Languages), Box<dyn Error>> {
    let mut languages = Vec::new();
    let mut english = String::new();
    let mut names = String::from("pub const LANGUAGES: &[(&str, &str)] = &[\n");
    for path in &inputs::folder(dir)? {
        let at = path.display();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            return Err(format!("{at}: not a .json file").into());
        }
        let tag = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let all: BTreeMap<String, Value> =
            serde_json::from_str(&inputs::text(path)?).map_err(|e| format!("{at}: {e}"))?;
        if tag == "en" {
            // A static, as in tables.rs: a constant would be compiled in at each use.
            writeln!(
                english,
                "pub const ENGLISH: findings::catalog::Entries = &EN;\n\
                 static EN: [(&str, &str); {}] = [",
                all.len()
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
        let mut texts = BTreeMap::new();
        for (id, entry) in all.iter().filter(|(id, _)| !id.starts_with('_')) {
            let text = entry.get("text").and_then(Value::as_str);
            let text = text.ok_or_else(|| format!("{at}: {id} has no text"))?;
            texts.insert(id.clone(), text.to_string());
        }
        languages.push((tag.to_ascii_lowercase(), texts));
    }
    Ok((format!("{english}{names}];\n"), languages))
}
