//! The texts of the data files (CamCraftLabs#711): every text field of every file that the crate
//! reads is shown (with an id) or named as not shown, English reads the files as they are, and a
//! language that has every id leaves no English text behind.
//! Provenance: our own tests.

#[path = "../../findings/tests/data_text_check/mod.rs"]
mod data_text_check;

use data_text_check::{catalog_problems, english_of, file, files_of, problems};
use mold::data::Table;
use mold::data_texts::{MACHINE, PLAIN, RULE, TABLE};
use serde_json::Value;

fn assert_good(found: Vec<String>) {
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn the_rules_have_their_texts_by_id() {
    let rules = files_of("data/mold/rules");
    assert!(rules.len() > 80, "{} rules", rules.len());
    assert_good(problems::<mold::rules::Rule>(&RULE, &rules));
    let ids = RULE.english(
        "CAST-DRAFT",
        &rules
            .iter()
            .find(|(k, _)| k == "CAST-DRAFT")
            .expect("rule")
            .1,
    );
    let ids: Vec<String> = ids.expect("json").into_iter().map(|(id, _)| id).collect();
    for want in [
        "title",
        "why",
        "numbers",
        "suggestions.0.fix",
        "suggestions.0.trade_off",
    ] {
        assert!(
            ids.contains(&format!("mold.rule.CAST-DRAFT.{want}")),
            "{want}: {ids:?}"
        );
    }
}

#[test]
fn the_tables_have_their_names_and_worded_values_by_id() {
    for name in ["processes", "materials", "crucibles"] {
        let mut files = file(&format!("data/mold/{name}.json"));
        files[0].0 = name.to_string();
        assert_good(problems::<Table>(&TABLE, &files));
    }
    let machines = files_of("data/mold/machines");
    assert_good(problems::<mold::data::Row>(&MACHINE, &machines));
    let materials = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/mold/materials.json"
    ))
    .expect("materials");
    let ids = TABLE.english("materials", &materials).expect("json");
    assert!(
        ids.contains(&(
            "mold.table.materials.rows.pp.name".into(),
            "Polypropylene (PP)".into()
        )),
        "{ids:?}"
    );
    // A word that the code matches keeps no id.
    assert!(
        !ids.iter()
            .any(|(_, text)| text == "under" || text == "about")
    );
}

#[test]
fn the_files_without_texts_are_named() {
    for path in [
        "data/mold/rules.json",
        "data/mold/score.json",
        "data/mold/machines.json",
    ] {
        assert_good(problems::<Value>(&PLAIN, &file(path)));
    }
    for dir in ["data/mold/sources", "data/mold/open_questions"] {
        assert_good(problems::<Value>(&PLAIN, &files_of(dir)));
    }
}

#[test]
fn a_catalog_may_translate_the_data_texts() {
    let mut data = english_of(&RULE, &files_of("data/mold/rules"));
    for name in ["processes", "materials", "crucibles"] {
        let mut files = file(&format!("data/mold/{name}.json"));
        files[0].0 = name.to_string();
        data.extend(english_of(&TABLE, &files));
    }
    data.extend(english_of(&MACHINE, &files_of("data/mold/machines")));
    assert!(data.len() > 600, "only {} data texts", data.len());
    assert_good(catalog_problems(&mold::catalog::CATALOGS, &data));
}

#[test]
fn english_reads_the_tables_as_they_are_written() {
    let plain: Table = serde_json::from_str(mold::MATERIALS_JSON).expect("plain");
    let read = mold::data::materials().expect("materials");
    assert_eq!(format!("{plain:?}"), format!("{read:?}"));
}
