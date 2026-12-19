//! The panel's `describe` stays cheap (CamCraftLabs#384): SolidCraft calls it before every entry
//! of a panel plugin, the `design.changed` listener's too, on the listener's fixed 1,000,000
//! fuel. Built through serde_json it cost about 700,000 of that in #389's mock harness (wasmtime
//! 48), so the listener ran out of fuel. It now copies report.rs's `LAYOUT` constants;
//! plugin.json's `runtime.ui` is written from the same constants.

use machinability_plugin::report::{LAYOUT, PANEL_TITLE, Widget, panel_declarations};
use machinability_plugin::text::t;
use serde_json::{Value, json};

const DESCRIBE: &str = include_str!("../src/component/panel.rs");

#[test]
fn describe_builds_no_json() {
    for json_use in ["serde_json", "panel_declarations", "Value"] {
        assert!(
            !DESCRIBE.contains(json_use),
            "src/component/panel.rs uses `{json_use}`: describe must copy report::LAYOUT, not build JSON"
        );
    }
    assert!(DESCRIBE.contains("report::LAYOUT"));
}

#[test]
fn every_child_is_a_node_of_the_layout() {
    for (i, w) in LAYOUT.iter().enumerate() {
        let children: Vec<u32> = match w {
            Widget::Group(c) => c.to_vec(),
            Widget::Tabs(t) => t.iter().map(|&(_, c)| c).collect(),
            _ => continue,
        };
        for c in children {
            assert!(
                (c as usize) < LAYOUT.len() && c as usize != i,
                "node {i} names child {c}"
            );
        }
    }
}

#[test]
fn the_manifest_panel_is_the_layout() {
    let d = panel_declarations();
    let panel = &d["panels"][0];
    assert_eq!(panel["title"], t(PANEL_TITLE));
    let nodes = panel["layout"]["nodes"].as_array().expect("nodes");
    assert_eq!(nodes.len(), LAYOUT.len());
    // The score table, and the one table a click on a row calls `show` from.
    assert_eq!(
        nodes[2]["widget"]["table"]["bind"],
        json!("/summary"),
        "the summary table"
    );
    let selectable: Vec<&Value> = nodes
        .iter()
        .filter(|n| n["widget"]["table"]["select"] == "single")
        .collect();
    assert_eq!(selectable.len(), 1);
    assert_eq!(selectable[0]["widget"]["table"]["bind"], "/findings");
    assert_eq!(selectable[0]["widget"]["table"]["on_select"], "show");
}
