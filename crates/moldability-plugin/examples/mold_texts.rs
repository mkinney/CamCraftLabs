//! Prints every English text of Moldability as JSON, for scripts/plugin-text/translate.py (CamCraftLabs#1107):
//! `{crate: {id: {"en": text, "from": key of the text}}}`, the texts of the data files included.
//! Usage: cargo run -p moldability-plugin --example mold_texts > texts.json
//! Provenance: our own code.

#[path = "../tests/all_texts/mod.rs"]
mod all_texts;

use serde_json::{Map, Value, json};

fn main() {
    let mut out = Map::new();
    for (name, texts) in all_texts::all() {
        let texts: Map<String, Value> = texts
            .into_iter()
            .map(|(id, en)| {
                let from = findings::catalog::text_key(&en);
                (id, json!({ "en": en, "from": from }))
            })
            .collect();
        out.insert(name.to_string(), texts.into());
    }
    println!("{:#}", Value::Object(out));
}
