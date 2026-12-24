//! Prints every English text of the crate as JSON, `[{"id", "english"}]`: the texts of the code
//! (src/text/en.rs) and of the data files. The translation tool reads it
//! (scripts/plugin-text/catalog_jobs.py, CamCraftLabs#1106).
//!
//! `cargo run -q -p machinability --example machinability_texts`
//! Provenance: our own code.

#[path = "../tests/data_ids/mod.rs"]
mod data_ids;

use machinability::text::CATALOGS;
use std::collections::BTreeMap;

fn main() {
    let own = CATALOGS
        .english
        .iter()
        .map(|(id, en)| (id.to_string(), en.to_string()));
    let all: BTreeMap<String, String> = own.chain(data_ids::all()).collect();
    let rows: Vec<_> = all
        .iter()
        .map(|(id, en)| serde_json::json!({ "id": id, "english": en }))
        .collect();
    println!("{}", serde_json::Value::from(rows));
}
