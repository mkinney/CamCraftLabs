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
    // A rule with `seeded_by` has its case in that test file instead: MOLD-HINGE, MOLD-GUSSET and
    // MOLD-BOSS-GAP, whose SolidCraft scripts are not made yet, and MOLD-THREAD, which needs a mark.
    let r = mold::rules::rules().expect("rules");
    let mut seeded = BTreeSet::new();
    for (id, rule) in r.part_check() {
        if let Some(file) = &rule.seeded_by {
            let path = format!("{}/tests/{file}", env!("CARGO_MANIFEST_DIR"));
            let test = std::fs::read_to_string(&path).expect(&path);
            assert!(test.contains(id), "{path} does not name {id}");
            seeded.insert(id.to_string());
        }
    }
    let fired: BTreeSet<String> = fired.union(&seeded).cloned().collect();
    let table: BTreeSet<String> = r
        .part_check()
        .map(|(id, _)| id)
        .chain(mold::cast::PART_RULES)
        .map(str::to_string)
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
