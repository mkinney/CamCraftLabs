//! Turns the texts of `locales/` into static tables when the crate is compiled (CamCraftLabs#1107):
//! the plugin runs on a counted budget, the `design.changed` listener on half of a fixed fuel
//! (CamCraftLabs#566) and `describe` on a fixed fuel (CamCraftLabs#384), so it reads no JSON while
//! it runs. The names of the materials and processes too (CamCraftLabs#1515).
//! Provenance: our own code.

#[path = "../../build-support/keyed_locales.rs"]
mod locales;
#[path = "../../build-support/review.rs"]
mod review;
#[path = "../../build-support/tables.rs"]
mod tables;

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let here = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    let (names, languages) = locales::read(&here.join("locales"))?;
    let tables = tables::tables(&languages)?;
    std::fs::write(out.join("locales.rs"), names + &tables)?;
    std::fs::write(out.join("row_names.rs"), row_names(&here)?)?;
    std::fs::write(out.join("reviewed.rs"), reviewed(&here)?)?;
    Ok(())
}

/// The `REVIEWED` table of the plugin (CamCraftLabs#1633): the languages that both this crate's
/// catalogs and the mold crate's say that a native speaker reviewed them. The build refuses a
/// catalog whose `_note` holds no word on the review.
fn reviewed(here: &Path) -> Result<String, Box<dyn Error>> {
    let own = review::files(&here.join("locales"))?;
    let mold = review::files(&here.join("../mold/locales"))?;
    let both: Vec<&str> = own
        .iter()
        .map(String::as_str)
        .filter(|tag| mold.iter().any(|m| m == tag))
        .collect();
    let mut out = String::from(
        "/// The languages whose catalogs say that a native speaker reviewed them \
         (CamCraftLabs#1633): empty while no catalog says it. The Settings and the saved report \
         drop the machine-translation notice for these.\npub const REVIEWED: &[&str] = &[\n",
    );
    for tag in both {
        let _ = writeln!(out, "    {tag:?},");
    }
    out.push_str("];\n");
    Ok(out)
}

/// The names of the rows of the material and process tables as `ENGLISH` and `OTHERS`, by
/// `<table>.<row id>`: the listener shows one of them, and the `mold` crate's own texts are packed.
/// A name without a translation is only in the English table.
fn row_names(here: &Path) -> Result<String, Box<dyn Error>> {
    let mut english = BTreeMap::new();
    for table in ["materials", "processes"] {
        let path = here.join(format!("../../data/mold/{table}.json"));
        println!("cargo:rerun-if-changed={}", path.display());
        let data: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path)?)?;
        let rows = data.get("rows").and_then(|r| r.as_object());
        for (id, row) in rows.ok_or_else(|| format!("{}: no rows", path.display()))? {
            let name = row.get("name").and_then(|n| n.as_str());
            let name = name.ok_or_else(|| format!("{}: {id} has no name", path.display()))?;
            english.insert(format!("{table}.{id}"), name.to_string());
        }
    }
    let (_, mut languages) = locales::read(&here.join("../mold/locales"))?;
    for (_, texts) in &mut languages {
        let own = english.keys().filter_map(|key| {
            let (table, id) = key.split_once('.')?;
            let text = texts.get(&format!("mold.table.{table}.rows.{id}.name"))?;
            Some((key.clone(), text.clone()))
        });
        *texts = own.collect();
    }
    let mut out = String::new();
    writeln!(
        out,
        "pub const ENGLISH: findings::catalog::Entries = &EN;\n\
         static EN: [(&str, &str); {}] = [",
        english.len()
    )?;
    for (id, name) in &english {
        writeln!(out, "    ({id:?}, {name:?}),")?;
    }
    writeln!(out, "];")?;
    Ok(out + &tables::tables(&languages)?)
}
