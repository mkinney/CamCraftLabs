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
        "{}/../../data/machinability/parts/plain_block.brep.json",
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
