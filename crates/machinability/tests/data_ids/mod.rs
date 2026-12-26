//! Every text of the data files of the crate, as (id, English), for the catalog checks: another
//! language's catalog may hold these ids too (CamCraftLabs#711).
//! Provenance: our own tests.
#![allow(dead_code)]

#[path = "../../../findings/tests/data_text_check/mod.rs"]
pub mod check;

use findings::catalog::Catalogs;
use machinability::data_texts::{FINISH, FREEFORM, HOLD_WAYS, MATERIALS, RULE, WORKSHEET};

/// The texts of the rules, the materials, the surface finish table, the 3D finishing feeds, the
/// ways to hold and the Make it page.
pub fn all() -> Vec<(String, String)> {
    let mut data = check::english_of(&RULE, &check::files_of("data/machinability/rules"));
    data.extend(check::english_of(
        &MATERIALS,
        &check::file("data/machinability/materials.json"),
    ));
    data.extend(check::english_of(
        &FINISH,
        &check::file("data/machinability/finish.json"),
    ));
    data.extend(check::english_of(
        &FREEFORM,
        &check::file("data/machinability/freeform.json"),
    ));
    data.extend(check::english_of(
        &HOLD_WAYS,
        &check::file("data/machinability/hold-ways.json"),
    ));
    data.extend(check::english_of(
        &WORKSHEET,
        &check::file("data/machinability/worksheet.json"),
    ));
    data
}

/// What is wrong with `catalogs`, a data id of another language being good.
pub fn catalog_problems(catalogs: &Catalogs) -> Vec<String> {
    check::catalog_problems(catalogs, &all())
}

/// The crate's catalogs with one more language `tag` that has the one text `id`.
pub fn with_language(tag: &'static str, id: &str, text: &str) -> Catalogs {
    check::with_language(&machinability::text::CATALOGS, tag, id, text)
}
