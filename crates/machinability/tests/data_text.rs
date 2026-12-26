//! The texts of the data files (CamCraftLabs#711): every text field of every file that the crate
//! reads is shown (with an id) or named as not shown, English reads the files as they are, and a
//! language that has every id leaves no English text behind.
//! Provenance: our own tests.

mod data_ids;

use data_ids::check::{file, files_of, problems};
use machinability::data_texts::{
    FINISH, FREEFORM, HOLD_WAYS, MACHINES, MATERIALS, PLAIN, RULE, WORKSHEET,
};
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
    // A suggestion is named by the hash of its texts, not by its place in the list.
    let fix = format!("machinability.rule.{key}.suggestions.");
    assert!(
        ids.iter().any(|id| id
            .strip_prefix(&fix)
            .and_then(|rest| rest.strip_suffix(".fix"))
            .is_some_and(|h| h.len() == 8 && h.chars().all(|c| c.is_ascii_hexdigit()))),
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
    // A group word that the code matches keeps no id either; the list's headings have one.
    assert!(!ids.iter().any(|(id, _)| id.ends_with("acetal.group")));
    assert!(ids.iter().any(|(_, en)| en == "Aluminium"));
    let finish = file("data/machinability/finish.json");
    assert_good(problems::<machinability::finish::Table>(&FINISH, &finish));
    // A process named by one word is a text too.
    let names: Vec<String> = FINISH
        .english("", &finish[0].1)
        .expect("json")
        .into_iter()
        .filter(|(id, _)| {
            id.starts_with("machinability.finish.processes.") && id.ends_with(".name")
        })
        .map(|(_, en)| en)
        .collect();
    for want in ["roller burnishing", "honing", "lapping"] {
        assert!(names.iter().any(|n| n == want), "{want}: {names:?}");
    }
}

#[test]
fn the_material_words_of_the_3d_finishing_feeds_have_ids() {
    let freeform = file("data/machinability/freeform.json");
    assert_good(problems::<machinability::freeform::Table>(
        &FREEFORM, &freeform,
    ));
    // The material word of each feed row and nothing else: no source, and no group that the code
    // matches.
    let words: Vec<String> = FREEFORM
        .english("", &freeform[0].1)
        .expect("json")
        .into_iter()
        .map(|(id, en)| {
            assert!(
                id.starts_with("machinability.freeform.feeds.") && id.ends_with(".material"),
                "{id}"
            );
            en
        })
        .collect();
    let table = machinability::freeform::table().expect("table");
    let rows: Vec<&String> = table.feeds.iter().map(|f| &f.material).collect();
    assert_eq!(words.iter().collect::<Vec<_>>(), rows);
    assert!(words.iter().any(|w| w == "steel"), "{words:?}");
}

#[test]
fn the_ways_to_hold_have_a_name_and_a_watch_by_id() {
    let table = file("data/machinability/hold-ways.json");
    assert_good(problems::<Value>(&HOLD_WAYS, &table));
    let mut found = HOLD_WAYS.english("", &table[0].1).expect("json");
    let mut want: Vec<(String, String)> = Vec::new();
    for row in machinability::holdways::rows().expect("table") {
        let id = format!("machinability.holdways.ways.{}", row.id);
        want.push((format!("{id}.name"), row.name));
        want.push((format!("{id}.watch"), row.watch));
    }
    found.sort();
    want.sort();
    assert_eq!(found, want);
    // Another language reads its own words, and the ids that the code matches stay.
    let german =
        machinability::text::with_language("de", machinability::holdways::rows).expect("table");
    assert_eq!(german[0].id, "vise");
    assert_eq!(german[0].when, "vise_pair");
    assert!(german[0].name.contains("Maschinenschraubstock"));
}

#[test]
fn the_files_without_texts_are_named() {
    assert_good(problems::<Value>(
        &MACHINES,
        &file("data/machinability/machines.json"),
    ));
    for name in ["rules", "counterbores", "threads"] {
        let path = format!("data/machinability/{name}.json");
        assert_good(problems::<Value>(&PLAIN, &file(&path)));
    }
}

#[test]
fn a_catalog_may_translate_the_data_texts() {
    let data = data_ids::all();
    assert!(data.len() > 400, "only {} data texts", data.len());
    assert_good(data_ids::catalog_problems(&machinability::text::CATALOGS));
    // The catalog check of tests/text.rs takes a data id of another language too.
    let (id, _) = data.iter().find(|(_, en)| en == "honing").expect("honing");
    let with = data_ids::with_language("zz", id, "Honen");
    assert_good(data_ids::catalog_problems(&with));
    // One more than without it: the catalogs may have data ids of their own.
    let before = machinability::text::CATALOGS.problems().len();
    assert_eq!(with.problems().len(), before + 1);
}

#[test]
fn english_reads_the_tables_as_they_are_written() {
    let read = machinability::material::table().expect("table");
    let written = machinability::material::table_as_written().expect("table");
    assert_eq!(format!("{read:?}"), format!("{written:?}"));
}

#[test]
fn the_make_it_table_has_its_texts_by_id() {
    let table = file("data/machinability/worksheet.json");
    assert_good(problems::<machinability::worksheet::table::Table>(
        &WORKSHEET, &table,
    ));
}
