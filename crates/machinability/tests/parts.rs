//! Each test part has its expected findings (data/machinability/expected.json).
//! The parts are read from the stored reader output (`<part>.brep.json`); the STEP files
//! themselves go through the reader container in tests/step_reader.rs (CI lane).

mod common;

use common::{data, expected};
use machinability::{Settings, analyze_file};

#[test]
fn every_part_has_its_expected_findings() {
    let fails = common::check_parts("brep.json");
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn clean_part_scores_full_and_is_easy() {
    let a = analyze_file(&data("parts/clean.brep.json"), &Settings::default()).expect("analyze");
    assert_eq!(a.score, 100.0);
    assert_eq!(a.verdict, "easy");
    assert!(a.report.findings.is_empty());
}

#[test]
fn every_rule_of_the_table_is_seeded_by_a_part_or_a_setting() {
    // rules not seeded by a part are seeded by a setting in tests/settings.rs,
    // tests/material_threads.rs and tests/near_travel.rs
    let by_setting = [
        "MACH-SMALL-RADIUS",
        "MACH-STOCK",
        "MACH-TRAVEL",
        "MACH-NEAR-TRAVEL",
        "MACH-MATERIAL",
        "MACH-THREAD",
    ];
    let exp = expected();
    let used: Vec<&str> = exp["parts"]
        .as_object()
        .expect("parts")
        .values()
        .flat_map(|p| {
            p["rules"]
                .as_object()
                .expect("rules")
                .keys()
                .map(String::as_str)
        })
        .collect();
    let rules = machinability::rules::rules().expect("rules");
    for id in rules.rules.keys() {
        assert!(
            used.contains(&id.as_str()) || by_setting.contains(&id.as_str()),
            "{id} has no seeded case"
        );
    }
}

#[test]
fn rules_table_is_complete() {
    let rules = machinability::rules::rules().expect("rules");
    for (id, r) in &rules.rules {
        assert!(id.starts_with("MACH-"), "{id}");
        assert!(
            !r.why.is_empty() && !r.source.is_empty() && !r.suggestions.is_empty(),
            "{id} is incomplete"
        );
    }
}
