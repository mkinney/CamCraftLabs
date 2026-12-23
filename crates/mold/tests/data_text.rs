//! The texts of the data files (CamCraftLabs#711): every text field of every file that the crate
//! reads is shown (with an id) or named as not shown, English reads the files as they are, and a
//! language that has every id leaves no English text behind.
//! Provenance: our own tests.

mod data_ids;

use data_ids::check::{file, files_of, problems};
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
    let draft = rules.iter().find(|(k, _)| k == "CAST-DRAFT").expect("rule");
    let ids = RULE.english("CAST-DRAFT", &draft.1);
    let ids: Vec<String> = ids.expect("json").into_iter().map(|(id, _)| id).collect();
    // A suggestion is named by the hash of its texts, not by its place in the list.
    let json: Value = serde_json::from_str(&draft.1).expect("json");
    let first = RULE.item_key(&json["suggestions"][0], "suggestions");
    for want in [
        "title".to_string(),
        "why".to_string(),
        "numbers".to_string(),
        format!("suggestions.{first}.fix"),
        format!("suggestions.{first}.trade_off"),
    ] {
        assert!(
            ids.contains(&format!("mold.rule.CAST-DRAFT.{want}")),
            "{want}: {ids:?}"
        );
    }
    // The hash is part of the id that a translator keeps: the example of the decision file.
    assert_eq!(first, "d4fdb124");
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
    // A word that the code matches keeps no id; one shown word has one.
    assert!(
        !ids.iter()
            .any(|(_, text)| text == "under" || text == "about")
    );
    assert!(ids.iter().any(|(_, text)| text == "polyethylene"));
    let vise = MACHINE
        .english(
            "galomb-b100",
            &machines
                .iter()
                .find(|(k, _)| k == "galomb-b100")
                .expect("machine")
                .1,
        )
        .expect("json");
    assert!(vise.iter().any(|(_, text)| text == "vise"), "{vise:?}");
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
    let data = data_ids::all();
    assert!(data.len() > 600, "only {} data texts", data.len());
    assert_good(data_ids::catalog_problems(&mold::catalog::CATALOGS));
    // The catalog check of tests/catalog.rs takes a data id of another language too.
    let (id, _) = data.iter().find(|(_, en)| en == "vise").expect("vise");
    let with = data_ids::with_language("zz", id, "Schraubstock");
    assert_good(data_ids::catalog_problems(&with));
    // One more than without it: the catalogs may have data ids of their own.
    let before = mold::catalog::CATALOGS.problems().len();
    assert_eq!(with.problems().len(), before + 1);
}

#[test]
fn english_reads_the_tables_as_they_are_written() {
    let plain: Table = serde_json::from_str(mold::MATERIALS_JSON).expect("plain");
    let read = mold::data::materials().expect("materials");
    assert_eq!(format!("{plain:?}"), format!("{read:?}"));
}
