//! The test parts (data/mold/parts, from tools/mold-parts/make_parts_plain.py) give the expected
//! findings of data/mold/expected.json: each of the ten rules fires on its part, and the clean
//! part gives none.

mod common;

use std::collections::BTreeSet;

#[test]
fn every_part_gives_its_expected_findings() {
    let fails = common::check_dir("parts", "brep.json");
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn the_parts_fire_every_rule_of_the_table() {
    let exp = common::expected();
    let fired: BTreeSet<String> = exp["parts"]
        .as_object()
        .expect("parts")
        .values()
        .flat_map(|p| p["rules"].as_object().expect("rules").keys().cloned())
        .collect();
    let table: BTreeSet<String> = mold::rules::rules()
        .expect("rules")
        .rules
        .keys()
        .cloned()
        .collect();
    assert_eq!(
        fired, table,
        "a rule of data/mold/rules.json has no test part that fires it"
    );
}

#[test]
fn the_clean_part_has_no_finding() {
    let exp = common::expected();
    assert_eq!(
        exp["parts"]["clean"]["rules"].as_object().map(|r| r.len()),
        Some(0)
    );
}
