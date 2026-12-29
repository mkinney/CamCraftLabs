//! Before the first check, and on a design without a part, the panel says in one line what to do and
//! beside each grey button why it is grey (CamCraftLabs#1498).
//! Provenance: our own tests.

use machinability_plugin::failure::{Plain, rate_cells};

use machinability_plugin::make_it::ASK_ENTRY;
use machinability_plugin::report::{Cell, LAYOUT, Widget, first};
use machinability_plugin::text::t;
use machinability_plugin::unrated;
use serde_json::json;

fn text(cells: &[(String, Cell)], table: &str) -> String {
    let start = format!("/{table}/");
    let rows = cells.iter().filter_map(|(p, c)| match c {
        Cell::Text(t) if p.starts_with(&start) && !p.ends_with("/id") => Some(t.as_str()),
        _ => None,
    });
    rows.collect::<Vec<_>>().join(" ").trim().to_string()
}

/// Each tab: its grey buttons have the reason in the status right under them, and in its table.
#[test]
fn each_tab_says_what_to_do_first() {
    let cells = first(t("panel.first"));
    assert_eq!(
        text(&cells, "summary"),
        "Not checked yet Press Check part first"
    );
    let first_line = "Press Check part first. Until then the other buttons here are grey.";
    for table in ["status", "step", "findings"] {
        assert_eq!(text(&cells, table), first_line, "{table}");
    }
    for list in ["say-fix", "say-all"] {
        assert_eq!(text(&cells, list), "Press Check part first", "{list}");
    }
    assert!(!text(&cells, "make").is_empty());
    let Widget::Tabs(tabs) = LAYOUT[3] else {
        panic!("no tabs");
    };
    for (label, child) in tabs {
        let Widget::Group(children) = LAYOUT[*child as usize] else {
            panic!("{label} is no group");
        };
        // The buttons, the status, what the buttons do (Fix and All), and one table under it.
        let widgets: Vec<&Widget> = children.iter().map(|c| &LAYOUT[*c as usize]).collect();
        let list = Widget::List { bind: "/status" };
        let status = widgets.iter().position(|w| **w == list).expect(label);
        let says = matches!(*label, "panel.tab.fix" | "panel.tab.all");
        assert_eq!(widgets.len() - status, if says { 3 } else { 2 }, "{label}");
        assert_eq!(
            *widgets[status],
            Widget::List { bind: "/status" },
            "{label}"
        );
        let button = |w: &&Widget| matches!(w, Widget::Switched(_));
        assert!(widgets[..status].iter().all(button), "{label}");
    }
    // Only Make it works: its run checks the design first.
    let on: Vec<&str> = cells
        .iter()
        .filter(|(_, c)| *c == Cell::Flag(true))
        .map(|(p, _)| p.as_str())
        .collect();
    assert_eq!(on, [plugin_panel::switch::path(ASK_ENTRY)]);
}

/// After a check of an empty design the reason stands in the panel, and the listener that runs right
/// after it draws the same rows; another design does not get it.
#[test]
fn what_a_press_said_stays_on_its_own_design() {
    let why = "There is no part in this design.";
    let empty = json!({"document_id": "a", "revision": "r:1"});
    let later = json!({"document_id": "a", "revision": "r:9"});
    let other = json!({"document_id": "b", "revision": "r:1"});
    let kept = unrated::said(&empty, why, None, None);
    let none = json!({});
    let panel = |kept, token| unrated::unrated(kept, token, || None, "none");
    assert_eq!(panel(Some(&kept), &later), first(why));
    for (kept, token) in [(Some(&kept), &other), (None, &empty), (Some(&kept), &none)] {
        assert_eq!(panel(kept, token), first("none"));
    }
    let plain = Plain {
        problem: why.into(),
        todo: "Open a part.".into(),
    };
    let kept = unrated::failed(&empty, &plain, None);
    // After the rows of the reason come only the empty ones: the page before it had one status row more.
    let (cells, reason) = (panel(Some(&kept), &later), rate_cells(&plain));
    let (same, left) = cells.split_at(reason.len());
    assert_eq!(same, reason);
    assert_eq!(left, [("/status/2/label".into(), Cell::Text("".into()))]);
    assert_eq!(panel(Some(&kept), &other), first("none"));
}

/// SolidCraft v0.75.0 lets a listener write cells and refuses `clear-data`: the whole panel then says
/// "could not refresh". So only the step into the workspace clears it.
#[test]
fn the_listener_does_not_clear_the_panel() {
    let source = include_str!("../src/component/changed.rs");
    assert_eq!(source.matches("clear_data(").count(), 1);
    assert!(source.contains("if entered {\n        ui::clear_data(PANEL)?;\n    }"));
    // The helpers of the presses clear it.
    let helpers = source.lines().find(|l| l.starts_with("use super::{"));
    let helpers = helpers.expect("the helpers");
    for name in ["first", "status", "draw"] {
        let used = helpers.split(|c: char| !c.is_alphanumeric() && c != '_');
        assert!(!used.into_iter().any(|w| w == name), "{name}");
    }
}
