//! Every English text that a user of Moldability can read, by the crate that holds its translation
//! (CamCraftLabs#1107): the plugin's own, the mold crate's with its data files, and the
//! machinability texts that a mold report shows.
//! Provenance: our own code.

use findings::catalog::Entries;
use machinability::text::MOLD_SHARED;
use std::collections::BTreeMap;

/// The texts of one crate, id to English.
pub type Texts = BTreeMap<String, String>;

fn owned(entries: Entries) -> Texts {
    entries
        .iter()
        .map(|(id, en)| (id.to_string(), en.to_string()))
        .collect()
}

/// The three crates, each with the texts that its locales/<tag>.json must have.
pub fn all() -> Vec<(&'static str, Texts)> {
    let mut mold = owned(mold::catalog::CATALOGS.english);
    mold.extend(mold::data_texts::english().expect("the data files"));
    let mut shared = owned(machinability::text::CATALOGS.english);
    shared.retain(|id, _| {
        let group = id.split('.').next().unwrap_or_default();
        MOLD_SHARED
            .iter()
            .any(|of| *of == id.as_str() || *of == group)
    });
    vec![
        ("machinability", shared),
        ("mold", mold),
        (
            "moldability-plugin",
            owned(moldability_plugin::text::CATALOGS.english),
        ),
    ]
}
