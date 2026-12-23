//! Every text of the data files of the crate, as (id, English), for the catalog checks: another
//! language's catalog may hold these ids too (CamCraftLabs#711).
//! Provenance: our own tests.
#![allow(dead_code)]

#[path = "../../../findings/tests/data_text_check/mod.rs"]
pub mod check;

use findings::catalog::Catalogs;
use mold::data_texts::{MACHINE, RULE, TABLE};

/// The texts of the rules, the three tables and the machines.
pub fn all() -> Vec<(String, String)> {
    let mut data = check::english_of(&RULE, &check::files_of("data/mold/rules"));
    for name in ["processes", "materials", "crucibles"] {
        let mut files = check::file(&format!("data/mold/{name}.json"));
        files[0].0 = name.to_string();
        data.extend(check::english_of(&TABLE, &files));
    }
    data.extend(check::english_of(
        &MACHINE,
        &check::files_of("data/mold/machines"),
    ));
    data
}

/// What is wrong with `catalogs`, a data id of another language being good.
pub fn catalog_problems(catalogs: &Catalogs) -> Vec<String> {
    check::catalog_problems(catalogs, &all())
}

/// The crate's catalogs with one more language `tag` that has the one text `id`.
pub fn with_language(tag: &'static str, id: &str, text: &str) -> Catalogs {
    check::with_language(&mold::catalog::CATALOGS, tag, id, text)
}
