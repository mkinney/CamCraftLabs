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

/// CamCraftLabs#263: the 72 sharp corners of the slot plate are one problem in 72 places (with
/// the six sides of expected.json; the default is top only since CamCraftLabs#261).
#[test]
fn the_slot_plate_has_one_group_of_72_corners() {
    let a =
        analyze_file(&data("parts/slot_plate.brep.json"), &common::six_sides()).expect("analyze");
    assert_eq!(a.report.findings.len(), 73);
    assert_eq!(a.problems, "2 problems in 73 places");
    let g = &a.groups[0];
    assert_eq!(
        (g.rule_id.as_str(), g.count, g.id),
        ("MACH-SHARP-CORNER", 72, 0)
    );
    assert_eq!(g.measured.as_deref(), Some("inside radius 0 mm"));
    assert_eq!(
        (a.groups[1].rule_id.as_str(), a.groups[1].count),
        ("MACH-THIN-WALL", 1)
    );
    // JSON keeps every place: each finding is in its group, and its mark names the group.
    for (i, (m, f)) in a.marks.iter().zip(&a.report.findings).enumerate() {
        let group = &a.groups[m.group];
        assert!(group.findings.contains(&i), "finding {i}");
        assert_eq!(group.rule_id, f.rule_id);
    }
    // The 4 walls of each of the 18 slots; each wall is in two corners.
    let mut faces: Vec<usize> = g
        .findings
        .iter()
        .flat_map(|&i| a.marks[i].faces.clone())
        .collect();
    faces.sort_unstable();
    faces.dedup();
    assert_eq!(faces.len(), 72);
    // One problem: 25 points and a quarter more for its places, not the cap of 50.
    let d = a
        .deductions
        .iter()
        .find(|d| d.rule_id == "MACH-SHARP-CORNER")
        .expect("deduction");
    assert_eq!((d.count, d.problems), (72, 1));
    assert!((d.points - 31.25).abs() < 1e-9, "{}", d.points);
    let json = serde_json::to_value(&a).expect("json");
    assert_eq!(json["groups"][0]["count"], 72);
    assert_eq!(json["marks"][71]["group"], 0);
    assert_eq!(
        json["report"]["findings"].as_array().map(Vec::len),
        Some(73)
    );
}

/// CamCraftLabs#267: the demo part's counts follow the tool radius, not the reader. The page (3 mm,
/// the default since CamCraftLabs#261) gave 11 sharp corners and 8 undercuts; a CLI run with the
/// old 1 mm default gave 19 and 7. The smaller tool reaches into the narrow features, and a corner
/// counts only when a direction along it reaches both its walls (a 3 mm tool cannot enter the
/// 6 mm T-slot neck or the 1.2 mm slot). The page and the CLI give the same findings for the part
/// at the same settings: crates/machinability-sc/tests/designs.rs and web/test.mjs compare them on
/// every design; these are the two settings' counts on the stored output.
#[test]
fn the_demo_part_counts_follow_the_tool_radius() {
    let counts = |r: f64| -> std::collections::BTreeMap<String, u64> {
        let s = Settings {
            tool_min_radius: r,
            ..common::six_sides()
        };
        let a = analyze_file(&data("parts/machinability_demo.brep.json"), &s).expect("analyze");
        common::counts(&a)
    };
    let three = counts(3.0);
    assert_eq!(three["MACH-SHARP-CORNER"], 11, "{three:?}");
    assert_eq!(three["MACH-UNDERCUT"], 8, "{three:?}");
    assert_eq!(three["MACH-SMALL-FEATURE"], 2, "{three:?}");
    let one = counts(1.0);
    assert_eq!(one["MACH-SHARP-CORNER"], 19, "{one:?}");
    assert_eq!(one["MACH-UNDERCUT"], 7, "{one:?}");
    assert_eq!(one["MACH-SMALL-FEATURE"], 1, "{one:?}");
}

/// The undercut of `loft_overhang` in expected.json is the block top under the boss that leans
/// out over it (CamCraftLabs#336): only the top cuts that floor, and the boss hides part of it
/// from the top with any tool. Before #336 the sides reached it edge-on, and only the 3 mm tool
/// radius (CamCraftLabs#261) left a part of it; a smaller tool leaves more of it now, not less.
#[test]
fn the_loft_overhang_undercut_is_the_block_top_under_the_overhang() {
    let share = |r: f64| -> (Vec<String>, String) {
        let s = Settings {
            tool_min_radius: r,
            ..common::six_sides()
        };
        let a = analyze_file(&data("parts/loft_overhang.brep.json"), &s).expect("analyze");
        let ids = a
            .report
            .findings
            .iter()
            .map(|f| f.rule_id.clone())
            .collect();
        let what = a.report.findings[0].what.clone();
        (ids, what)
    };
    // Its lofted walls are finished in 3D with either tool (CamCraftLabs#335).
    for r in [3.0, 1.0] {
        let (ids, what) = share(r);
        assert_eq!(
            ids,
            ["MACH-UNDERCUT", "MACH-SETUPS", "MACH-FREEFORM-FINISH"],
            "tool radius {r}"
        );
        assert!(what.contains("plane face 0 "), "{what}");
    }
}

#[test]
fn loft_overhang_from_the_top_only_still_finds_the_overhang() {
    let a = analyze_file(&data("parts/loft_overhang.brep.json"), &Settings::default())
        .expect("analyze");
    assert_eq!(a.setup_directions, ["top"]);
    assert!(
        a.report
            .findings
            .iter()
            .any(|f| f.rule_id == "MACH-UNDERCUT")
    );
}

#[test]
fn every_rule_of_the_table_is_seeded_by_a_part_or_a_setting() {
    // rules not seeded by a part are seeded by a setting in tests/settings.rs,
    // tests/material_threads.rs, tests/near_travel.rs and tests/finish.rs; MACH-HOLD by a test
    // part turned over in tests/hold.rs
    let by_setting = [
        "MACH-HOLD",
        "MACH-FINISH",
        "MACH-SMALL-RADIUS",
        "MACH-STOCK",
        "MACH-TRAVEL",
        "MACH-NEAR-TRAVEL",
        "MACH-MATERIAL",
        "MACH-THREAD",
        // tests/thread_engage.rs (CamCraftLabs#635)
        "MACH-THREAD-ENGAGE",
        "MACH-COOLANT",
        // a picked machine with specs, tests/machine_specs.rs (CamCraftLabs#572)
        "MACH-SPINDLE-SPEED",
        // a test block with a small hole, src/hole_small_tests.rs (CamCraftLabs#637)
        "MACH-HOLE-SMALL",
        // a sheet material on a bent angle, tests/sheet_bend.rs (CamCraftLabs#642)
        "MACH-SHEET-BEND",
        // a counterbore made face by face, tests/cbore.rs (CamCraftLabs#640)
        "MACH-CBORE",
        // the setting hardened and a steel, tests/harden.rs (CamCraftLabs#617)
        "MACH-HARDEN",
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
