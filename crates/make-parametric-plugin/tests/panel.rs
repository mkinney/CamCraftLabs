//! The panel's view of a scan: a toolbar, a status line and the table of groups with tick,
//! name, value and users of each group. CamCraftLabs#742.

mod common;

use make_parametric_plugin::panel;
use plugin_panel::Cell;
use serde_json::json;

#[test]
fn the_panel_has_a_toolbar_a_status_line_and_the_groups_table() {
    let ui = panel::declarations();
    let p = &ui["panels"][0];
    assert_eq!(p["id"], panel::PANEL);
    let nodes = p["layout"]["nodes"].as_array().expect("nodes");
    assert_eq!(nodes[0]["widget"]["group"], json!([1, 2, 3, 4]));
    let labels: Vec<&str> = nodes[3]["widget"]["table"]["columns"]
        .as_array()
        .expect("columns")
        .iter()
        .filter_map(|c| c["label"].as_str())
        .collect();
    assert_eq!(labels, ["Use", "Name", "Value", "Used by"]);
    assert_eq!(nodes[3]["widget"]["table"]["on_select"], "tick");
    assert_eq!(nodes[3]["widget"]["table"]["on_edit"], "rename");
    let buttons: Vec<&str> = nodes[1]["widget"]["toolbar"]
        .as_array()
        .expect("toolbar")
        .iter()
        .filter_map(|b| b["entry"].as_str())
        .collect();
    assert_eq!(buttons, ["scan", "apply", "rename", "tidy", "tidy_apply"]);
    // Tidy history's table (CamCraftLabs#989): Step and Change, nothing to click.
    let tidy = &nodes[4]["widget"]["table"];
    assert_eq!(tidy["bind"], panel::TIDY);
    assert_eq!(tidy["columns"][0]["label"], "Step");
    assert_eq!(tidy["columns"][1]["label"], "Change");
    assert_eq!(tidy["select"], "none");
    let cells = panel::tidy_cells(&[("Box1".into(), "new name: A, box 1".into())], "s");
    assert!(cells.contains(&("/tidy/0/step".into(), Cell::Text("Box1".into()))));
}

#[test]
fn the_cells_show_tick_name_value_and_users_of_each_group() {
    let groups =
        make_parametric_plugin::scan_replies(&common::doc(), &common::details(), &common::list());
    let status = panel::scanned(&groups);
    assert!(status.starts_with(&format!("{} groups", groups.len())));
    let cells = panel::cells(&groups, &status);
    let cell = |path: &str| {
        cells
            .iter()
            .find(|(p, _)| p == path)
            .map(|(_, c)| c.clone())
            .unwrap_or_else(|| panic!("no cell {path}"))
    };
    assert_eq!(cell("/status/0/text"), Cell::Text(status.clone()));
    let k = groups
        .iter()
        .position(|g| g.name == "m6_clearance")
        .expect("holes");
    assert_eq!(cell(&format!("/groups/{k}/use")), Cell::Text("yes".into()));
    assert_eq!(
        cell(&format!("/groups/{k}/value")),
        Cell::Text("6.6 mm".into())
    );
    assert_eq!(
        cell(&format!("/groups/{k}/used_by")),
        Cell::Text("4: Hole1, Hole2, Hole3, Hole4".into())
    );
    assert_eq!(
        panel::scanned(&[]),
        make_parametric_plugin::text::t("status.nothing")
    );
}

#[test]
fn the_scan_reply_lists_the_groups_for_agents() {
    let groups =
        make_parametric_plugin::scan_replies(&common::doc(), &common::details(), &common::list());
    let skipped = make_parametric_plugin::skipped_replies(
        &common::doc(),
        &common::details(),
        &common::list(),
    );
    let reply = make_parametric_plugin::scan_reply(&groups, &skipped);
    let holes = reply["groups"]
        .as_array()
        .expect("groups")
        .iter()
        .find(|g| g["name"] == "m6_clearance")
        .expect("holes");
    assert_eq!(
        holes["used_by"],
        json!(["Hole1", "Hole2", "Hole3", "Hole4"])
    );
    assert_eq!(holes["members"][0]["param"], "d4");
    assert_eq!(holes["quantity"], "length");
    assert_eq!(reply["inputs"], 19);
    // The two expressions and the driven dimension, each with its reason.
    let reasons: Vec<(&str, &str)> = reply["skipped"]
        .as_array()
        .expect("skipped")
        .iter()
        .map(|s| {
            (
                s["param"].as_str().unwrap_or(""),
                s["reason"].as_str().unwrap_or(""),
            )
        })
        .collect();
    assert_eq!(
        reasons,
        [
            ("d21", "expression"),
            ("span", "driven"),
            ("d34", "expression")
        ]
    );
}

#[test]
fn a_panel_click_is_told_from_a_direct_call() {
    let click = json!({"panel": "make-parametric", "event": "select", "path": "/groups", "row": "g2", "value": null});
    assert!(panel::is_panel_event(&click));
    assert_eq!(panel::event_row(&click).as_deref(), Some("g2"));
    assert!(!panel::is_panel_event(&json!({"groups": ["g2"]})));
    assert_eq!(panel::event_row(&json!({"row": ""})), None);
}
