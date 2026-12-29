//! What a button does now, or why it is grey, stands above the list of its tab (CamCraftLabs#1498): SolidCraft
//! v0.75.0 keeps the scroll of a table when its rows change, so a line in the table can be out of sight.
//! Provenance: our own tests on parts drawn for this repository.

use moldability_plugin::kept::{Kept, failed_cells, first_cells};
use moldability_plugin::layout::{LAYOUT, WORKSPACES};
use moldability_plugin::steps::{NEXT, OTHER, WHY};
use moldability_plugin::{manifest, mold_tab, options};
use plugin_panel::{Cell, Widget};
use serde_json::{Value, json};

fn panel(name: &str, values: &Value) -> Kept {
    let path = format!(
        "{}/../../data/mold/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let step = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let s = options::settings(values).expect("settings");
    let checked = moldability_plugin::check(&step, &s, &["Body1".to_string()], &[]);
    let mut p = checked.expect("check").panel;
    let missing = mold_tab::missing(&s, options::machine(values), None, 1, 0);
    p.mold_ready = missing.is_empty();
    p.mold = mold_tab::tab(&s.process, missing, None);
    p
}

/// The rows of the list `bind` as one text.
fn text(cells: &[(String, Cell)], bind: &str) -> String {
    let start = format!("/{bind}/");
    let rows = cells.iter().filter_map(|(p, c)| match c {
        Cell::Text(t) if p.starts_with(&start) && !p.ends_with("/id") => Some(t.as_str()),
        _ => None,
    });
    rows.collect::<Vec<_>>().join(" ").trim().to_string()
}

#[test]
fn it_stands_between_the_status_and_the_table_of_each_tab_with_fixes() {
    let Widget::Tabs(tabs) = LAYOUT[3] else {
        panic!("no tabs");
    };
    let says = ["/say-fix", "/say-all", "/say-mold"];
    for ((label, child), bind) in tabs.iter().zip(says) {
        let Widget::Group(children) = LAYOUT[*child as usize] else {
            panic!("{label} is no group");
        };
        let [.., status, say, table] = children else {
            panic!("{label}: {children:?}");
        };
        assert_eq!(LAYOUT[*status as usize], Widget::List { bind: "/status" });
        assert_eq!(LAYOUT[*say as usize], Widget::List { bind }, "{label}");
        assert!(matches!(LAYOUT[*table as usize], Widget::Table { .. }));
    }
    // The answer on top has no header, which would take the room of two rows of the step.
    assert_eq!(LAYOUT[2], Widget::List { bind: "/summary" });
}

/// **Other way** changes the line there, also while **Why?** is open: it does not look dead.
#[test]
fn other_way_changes_the_line_above_the_step() {
    let mut p = panel("draft", &json!({}));
    assert_eq!(
        text(&p.cells(), "say-fix"),
        // The button tilts the walls of the findings, the one count of the step (#1512).
        "Fix this: tilts 2 walls by 0.5-1 deg."
    );
    p.steps.press(WHY).expect("why");
    let mut seen = vec![text(&p.cells(), "say-fix")];
    for _ in 1..p.steps.list[0].ways.len() {
        p.steps.press(OTHER).expect("other way");
        let now = text(&p.cells(), "say-fix");
        assert!(now.starts_with("By hand: "), "{now}");
        assert!(!seen.contains(&now), "{now}");
        // Not a second time in the table, where it would be out of sight.
        assert!(!text(&p.cells(), "step").contains(&now), "{now}");
        seen.push(now);
    }
    p.steps.press(NEXT).expect("next");
    let corners = text(&p.cells(), "say-fix");
    assert!(corners.starts_with("Fix this: rounds 8 inside edges"));
}

#[test]
fn each_grey_button_has_its_reason_above_the_list() {
    // No fix: both are grey.
    let clean = panel("clean", &json!({}));
    let said = text(&clean.cells(), "say-all");
    for button in ["Fix draft: ", "Round corners: "] {
        assert!(said.contains(button), "{said}");
    }
    assert_eq!(text(&clean.cells(), "say-fix"), "Nothing to fix");
    // Both work: what the first one does, and the other one's line is in the list.
    let draft = panel("draft", &json!({}));
    assert!(text(&draft.cells(), "say-all").starts_with("Fix draft: tilts 2 walls"));
    assert!(text(&draft.cells(), "findings").starts_with("Round corners: rounds 8"));
    // One is grey: its reason is above, and what the other does is on top of the list.
    let mut one = draft.clone();
    one.steps.list.retain(|s| s.rule_id == "MOLD-CORNER");
    assert!(text(&one.cells(), "say-all").starts_with("Fix draft: "));
    assert!(text(&one.cells(), "findings").starts_with("Round corners: rounds 8"));
}

#[test]
fn the_tab_mold_says_what_is_missing_above_its_list() {
    let none = panel("boss", &json!({}));
    assert_eq!(
        text(&none.cells(), "say-mold"),
        "Missing before a mold can be made: No injection machine is chosen."
    );
    let mut ready = panel("boss", &json!({"machine": "pim-150a", "material": "ps"}));
    assert_eq!(
        text(&ready.cells(), "say-mold"),
        "Make mold: nothing is missing."
    );
    // After a refused press.
    mold_tab::told(
        &mut ready.mold,
        "The mold does not fit (MOLD-SHOT): too small.",
    );
    ready.mold_ready = false;
    let said = text(&ready.cells(), "say-mold");
    assert!(
        said.starts_with("No mold was made. Change the part"),
        "{said}"
    );
}

#[test]
fn without_a_check_each_list_says_what_to_press() {
    for bind in ["say-fix", "say-all", "say-mold"] {
        let cells = first_cells(&mold_tab::first(), None);
        assert_eq!(text(&cells, bind), "Press Check part first", "{bind}");
    }
    // After a check that failed, the lists say what to do instead: pressing Check part again
    // is not the way out (CamCraftLabs#1498, review of #1499).
    let cells = failed_cells("No body.", "Open one.");
    for bind in ["say-fix", "say-all", "say-mold"] {
        assert_eq!(text(&cells, bind), "Open one.", "{bind}");
    }
}

/// The panel is hidden until the user asks for it, and again when the user leaves the workspace: with a
/// second plugin it would take half of the column there.
#[test]
fn the_panel_belongs_to_its_own_workspace() {
    let m = manifest::manifest("1.2.3").expect("manifest");
    let ui = &m["runtime"]["ui"];
    assert_eq!(ui["panels"][0]["initially_visible"], false);
    assert_eq!(ui["workspaces"][0]["on_enter"], "changed");
    assert_eq!(ui["workspaces"][0]["on_exit"], WORKSPACES[0].on_exit);
    let entries = m["runtime"]["entries"].as_array().expect("entries");
    let leave = entries.iter().find(|e| e["name"] == WORKSPACES[0].on_exit);
    let leave = leave.expect("entry");
    // SolidCraft takes only an entry that reads there; in a menu it would hide the panel.
    assert_eq!(
        (&leave["effect"], &leave["host_ui"]),
        (&json!("read"), &json!(false))
    );
    let source = include_str!("../src/component/changed.rs");
    let body = source.split("fn leave(").nth(1).expect("leave");
    let body = body.split("\n}\n").next().expect("its end");
    assert!(body.contains("show_panel(PANEL, false)"), "{body}");
}
