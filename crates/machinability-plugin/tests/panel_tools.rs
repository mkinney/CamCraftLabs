//! The panel's rating rows name the tools that are no finding (CamCraftLabs#425): the stock
//! chamfer of the test part `edge_chamfer` is a MACH-EDGE-CHAMFER tool line, and its odd chamfer a
//! finding of the same rule.

use machinability::{Settings, analyze_file};
use machinability_plugin::panel;

#[test]
fn the_rating_rows_show_the_stock_chamfer_tool() {
    let path = format!(
        "{}/../../data/machinability/parts/edge_chamfer.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let a = analyze_file(&path, &Settings::default()).expect("analyze");
    let ids: Vec<&str> = a
        .report
        .findings
        .iter()
        .map(|f| f.rule_id.as_str())
        .collect();
    assert_eq!(ids, ["MACH-EDGE-CHAMFER"]);
    let lines = panel::rating_lines(&a, &["Body".to_string()], 8);
    let all = lines.join(" ");
    assert!(
        all.contains("MACH-EDGE-CHAMFER: 90 deg chamfer mill from the top, 1 pass per edge."),
        "{lines:#?}"
    );
}

/// CamCraftLabs#1084: the panel shows the ways to hold each setup, the best first.
#[test]
fn the_rating_rows_show_the_ways_to_hold() {
    let path = format!(
        "{}/../../data/machinability/parts/low_plate.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let a = analyze_file(&path, &Settings::default()).expect("analyze");
    let lines = panel::rating_lines(&a, &["Body".to_string()], 8);
    let all = lines.join(" ");
    assert!(
        all.contains("hold top: a vise with plain jaws on parallels"),
        "{lines:#?}"
    );
    assert!(all.contains("; or step jaws in the vise"), "{lines:#?}");
    assert!(
        all.contains("watch: the milling force presses the part down"),
        "{lines:#?}"
    );
}

/// CamCraftLabs#1084: a setup with no way to hold it gets the line of the plan, which says what is
/// missing.
#[test]
fn the_rating_rows_say_what_is_missing_for_a_setup_with_no_way() {
    let path = format!(
        "{}/../../data/machinability/parts/round_bar.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let s = Settings {
        directions: vec![[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]],
        vise_width: 40.0,
        ..Settings::default()
    };
    let a = analyze_file(&path, &s).expect("analyze");
    assert!(a.hold_ways.iter().all(Vec::is_empty), "{:?}", a.hold_ways);
    let all = panel::rating_lines(&a, &["Body".to_string()], 8).join(" ");
    for side in ["right", "left"] {
        let line = format!("hold {side}: held by its parallel faces it needs a vise that opens to");
        assert!(all.contains(&line), "{all}");
    }
}

/// CamCraftLabs#1512: the rating says which bodies it checked when the design has more than one,
/// and stays quiet about it when there is only one.
#[test]
fn the_rating_rows_say_when_all_bodies_are_checked_as_one_part() {
    let path = format!(
        "{}/../../data/machinability/parts/edge_chamfer.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let a = analyze_file(&path, &Settings::default()).expect("analyze");
    let two = panel::rating_lines(&a, &["Body".to_string(), "Lid".to_string()], 8);
    assert!(
        two.contains(&"All 2 bodies of the design are checked as one part.".to_string()),
        "{two:#?}"
    );
    let one = panel::rating_lines(&a, &["Body".to_string()], 8);
    assert!(
        !one.iter().any(|l| l.contains("bodies of the design")),
        "{one:#?}"
    );
}
