//! Turns the texts of `locales/` into static tables when the crate is compiled (CamCraftLabs#1107):
//! the plugin runs on a counted budget, the `design.changed` listener on half of a fixed fuel
//! (CamCraftLabs#566) and `describe` on a fixed fuel (CamCraftLabs#384), so it reads no JSON while
//! it runs. The names of the materials and processes too (CamCraftLabs#1515).
//! Provenance: our own code.

#[path = "../../build-support/inputs.rs"]
mod inputs;
#[path = "../../build-support/keyed_locales.rs"]
mod locales;
#[path = "../../build-support/review.rs"]
mod review;
#[path = "../../build-support/review_table.rs"]
mod review_table;
#[path = "../../build-support/tables.rs"]
mod tables;

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The catalogs whose texts the plugin shows: its own, the mold crate's findings, the cards,
/// pictures and part readers of the machinability crate (docs/decisions/1107-moldability-locales.md),
/// and the names of the faces of the machinability plugin (`faces::label`, in src/report.rs).
/// A language is reviewed when each of them says so (CamCraftLabs#1633).
const CATALOGS: [&str; 4] = [
    "locales",
    "../mold/locales",
    "../machinability/locales",
    "../machinability-plugin/locales",
];

fn main() -> Result<(), Box<dyn Error>> {
    let here = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    let (names, languages) = locales::read(&here.join("locales"))?;
    let tables = tables::tables(&languages)?;
    std::fs::write(out.join("locales.rs"), names + &tables)?;
    std::fs::write(out.join("row_names.rs"), row_names(&here)?)?;
    std::fs::write(
        out.join("reviewed.rs"),
        review_table::table(&CATALOGS.map(|dir| here.join(dir)))?,
    )?;
    Ok(())
}

/// The names of the rows of the material and process tables as `ENGLISH` and `OTHERS`, by
/// `<table>.<row id>`: the listener shows one of them, and the `mold` crate's own texts are packed.
/// A name without a translation is only in the English table.
fn row_names(here: &Path) -> Result<String, Box<dyn Error>> {
    let mut english = BTreeMap::new();
    for table in ["materials", "processes"] {
        let path = here.join(format!("../../data/mold/{table}.json"));
        let data: serde_json::Value = serde_json::from_str(&inputs::text(&path)?)?;
        let rows = data.get("rows").and_then(|r| r.as_object());
        for (id, row) in rows.ok_or_else(|| format!("{}: no rows", path.display()))? {
            let name = row.get("name").and_then(|n| n.as_str());
            let name = name.ok_or_else(|| format!("{}: {id} has no name", path.display()))?;
            english.insert(format!("{table}.{id}"), name.to_string());
        }
    }
    // The user's own resin and filled mix of a silicone mold (CamCraftLabs#961) have a name in the
    // `mold` crate's catalog and no row, because they have no values.
    let named = [
        ("materials.resin-own", "silicone.check.own.resin"),
        ("materials.filled-own", "silicone.check.own.filled"),
    ];
    let catalog = here.join("../mold/src/catalog/en/silicone_check.rs");
    println!("cargo:rerun-if-changed={}", catalog.display());
    let source = std::fs::read_to_string(&catalog)?;
    for (key, id) in named {
        let start = format!("(\"{id}\", \"");
        let text = source
            .split_once(&start)
            .and_then(|(_, rest)| rest.split_once("\"),"));
        let (name, _) = text.ok_or_else(|| format!("{}: no text {id}", catalog.display()))?;
        english.insert(key.to_string(), name.to_string());
    }
    let (_, mut languages) = locales::read(&here.join("../mold/locales"))?;
    for (_, texts) in &mut languages {
        let own = english.keys().filter_map(|key| {
            let (table, id) = key.split_once('.')?;
            let catalog_id = named
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, id)| id.to_string());
            let catalog_id = catalog_id.unwrap_or(format!("mold.table.{table}.rows.{id}.name"));
            let text = texts.get(&catalog_id)?;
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
