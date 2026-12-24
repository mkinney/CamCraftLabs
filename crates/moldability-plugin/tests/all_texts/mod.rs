//! Every English text that a user of Moldability can read, by the crate that holds its translation
//! (CamCraftLabs#1107): the plugin's own and the mold crate's with its data files. The
//! machinability texts that a mold report also shows are translated with that crate
//! (CamCraftLabs#1106) and tested there.
//! Provenance: our own code.

use findings::catalog::Entries;
use std::collections::BTreeMap;

/// The texts of one crate, id to English.
pub type Texts = BTreeMap<String, String>;

fn owned(entries: Entries) -> Texts {
    entries
        .iter()
        .map(|(id, en)| (id.to_string(), en.to_string()))
        .collect()
}

/// The two crates, each with the texts that its locales/<tag>.json must have.
pub fn all() -> Vec<(&'static str, Texts)> {
    let mut mold = owned(mold::catalog::CATALOGS.english);
    mold.extend(mold::data_texts::english().expect("the data files"));
    vec![
        ("mold", mold),
        (
            "moldability-plugin",
            owned(moldability_plugin::text::CATALOGS.english),
        ),
    ]
}
