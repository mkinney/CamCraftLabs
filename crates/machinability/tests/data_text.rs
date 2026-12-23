//! The texts of the data files (CamCraftLabs#711): every text field of every file that the crate
//! reads is shown (with an id) or named as not shown, English reads the files as they are, and a
//! language that has every id leaves no English text behind.
//! Provenance: our own tests.

#[path = "../../findings/tests/data_text_check/mod.rs"]
mod data_text_check;

use data_text_check::{catalog_problems, english_of, file, files_of, problems};
use machinability::data_texts::{FINISH, MACHINES, MATERIALS, PLAIN, RULE};
use serde_json::Value;

fn assert_good(found: Vec<String>) {
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn the_rules_have_their_texts_by_id() {
    let rules = files_of("data/machinability/rules");
    assert!(rules.len() > 40, "{} rules", rules.len());
    assert_good(problems::<machinability::rules::Rule>(&RULE, &rules));
    let (key, json) = &rules[0];
    let ids: Vec<String> = RULE
        .english(key, json)
        .expect("json")
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    assert!(
        ids.contains(&format!("machinability.rule.{key}.title")),
        "{ids:?}"
    );
    assert!(
        ids.contains(&format!("machinability.rule.{key}.suggestions.0.fix")),
        "{ids:?}"
    );
}

#[test]
fn the_materials_and_the_finish_have_their_texts_by_id() {
    let materials = file("data/machinability/materials.json");
    assert_good(problems::<machinability::material::Table>(
        &MATERIALS, &materials,
    ));
    let ids = MATERIALS.english("", &materials[0].1).expect("json");
    let name = (
        "machinability.materials.materials.aluminum-6061.name".to_string(),
        "Aluminium 6061-T6".to_string(),
    );
    assert!(ids.contains(&name), "{ids:?}");
    // The ISO group letter is an id that the code matches, and the top note is for maintainers.
    assert!(
        !ids.iter()
            .any(|(id, _)| id.ends_with("aluminum-6061.group")
                || id == "machinability.materials.note")
    );
    let finish = file("data/machinability/finish.json");
    assert_good(problems::<machinability::finish::Table>(&FINISH, &finish));
}

#[test]
fn the_files_without_texts_are_named() {
    assert_good(problems::<Value>(
        &MACHINES,
        &file("data/machinability/machines.json"),
    ));
    for name in ["rules", "freeform", "counterbores", "threads"] {
        let path = format!("data/machinability/{name}.json");
        assert_good(problems::<Value>(&PLAIN, &file(&path)));
    }
}

#[test]
fn a_catalog_may_translate_the_data_texts() {
    let mut data = english_of(&RULE, &files_of("data/machinability/rules"));
    data.extend(english_of(
        &MATERIALS,
        &file("data/machinability/materials.json"),
    ));
    data.extend(english_of(&FINISH, &file("data/machinability/finish.json")));
    assert!(data.len() > 400, "only {} data texts", data.len());
    assert_good(catalog_problems(&machinability::text::CATALOGS, &data));
}

#[test]
fn english_reads_the_tables_as_they_are_written() {
    let read = machinability::material::table().expect("table");
    let written = machinability::material::table_as_written().expect("table");
    assert_eq!(format!("{read:?}"), format!("{written:?}"));
}
