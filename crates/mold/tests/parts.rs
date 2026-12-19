//! The test parts (data/mold/parts, from tools/mold-parts/make_parts_plain.py) give the expected
//! findings of data/mold/expected.json: each of the ten rules fires on its part, and the clean
//! part gives none; checked for gravity casting (the cast-* entries, CamCraftLabs#235), the
//! parts fire each of the eleven CAST-* part rules. The dedicated CamCraftLabs#627 plate extends
//! the coverage corpus with the blind-hole floor rule (provenance: our own fixture).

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
    let mut fired: BTreeSet<String> = exp["parts"]
        .as_object()
        .expect("parts")
        .values()
        .flat_map(|p| p["rules"].as_object().expect("rules").keys().cloned())
        .collect();
    let floor = mold::check_file(
        &common::data("test-parts/floor_note.brep.json"),
        &mold::Settings::default(),
    )
    .expect("dedicated floor fixture");
    assert!(
        floor
            .report
            .findings
            .iter()
            .any(|f| f.rule_id == "MOLD-HOLE-FLOOR")
    );
    fired.extend(floor.report.findings.iter().map(|f| f.rule_id.clone()));
    // The plastic part check (CamCraftLabs#232) and the casting part check (CamCraftLabs#235).
    // MOLD-HINGE is fired by data/mold/test-parts/hinge_* (tests/hinges.rs), whose SolidCraft
    // script is not made yet (CamCraftLabs#626), so it has no entry here.
    // MOLD-GUSSET is fired by data/mold/test-parts/gusset_* (tests/gussets.rs), whose
    // SolidCraft script is not made yet (CamCraftLabs#624), so it has no entry here.
    // MOLD-BOSS-GAP is fired by data/mold/test-parts/boss_* (tests/boss_gaps.rs), whose
    // SolidCraft script is not made yet (CamCraftLabs#625), so it has no entry here.
    // MOLD-THREAD needs a mark of the user, which the page does not take: tests/thread.rs fires
    // it (CamCraftLabs#644).
    let table: BTreeSet<String> = mold::hit::PART_RULES
        .iter()
        .chain(mold::cast::PART_RULES.iter())
        .filter(|r| **r != "MOLD-GUSSET")
        .filter(|r| **r != "MOLD-BOSS-GAP")
        .filter(|r| **r != "MOLD-HINGE")
        .filter(|r| **r != "MOLD-THREAD")
        .map(|s| s.to_string())
        .collect();
    assert_eq!(
        fired, table,
        "a rule of the part check has no test part that fires it"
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
