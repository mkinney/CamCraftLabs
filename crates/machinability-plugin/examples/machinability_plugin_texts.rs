//! Prints every English text of the plugin as JSON, `[{"id", "english"}]`, for the translation tool
//! (scripts/plugin-text/catalog_jobs.py, CamCraftLabs#1106).
//!
//! `cargo run -q -p machinability-plugin --example machinability_plugin_texts`
//! Provenance: our own code.

fn main() {
    let rows: Vec<_> = machinability_plugin::text::CATALOGS
        .english
        .iter()
        .map(|(id, en)| serde_json::json!({ "id": id, "english": en }))
        .collect();
    println!("{}", serde_json::Value::from(rows));
}
