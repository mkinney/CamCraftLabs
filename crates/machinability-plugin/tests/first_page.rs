//! Before the first check, and on a design without a part, the panel says in one line what to do and
//! beside each grey button why it is grey (CamCraftLabs#1498).
//! Provenance: our own tests.

use machinability_plugin::failure::{Plain, rate_cells};

use machinability_plugin::make_it::ASK_ENTRY;
use machinability_plugin::report::{Cell, LAYOUT, Widget, first, first_with_log};
use machinability_plugin::runlog;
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

/// The Log tab keeps the saved log after a restart (CamCraftLabs#1505): the panel before the
/// first check of a new SolidCraft lists the earlier runs, as the panel after a run does, and the
/// status still says what to do first.
#[test]
fn the_log_tab_keeps_the_saved_log_after_a_restart() {
    let run = runlog::Run {
        started: 951_868_800,
        seconds: 4,
        entry: "rate".into(),
        design: "Body1".into(),
        faces: Some(171),
        memory_bytes: 50 << 20,
        memory_limit_bytes: 512 << 20,
        result: "score 39, 73 findings".into(),
    };
    let line = runlog::line(&run);
    let rows = runlog::rows(std::slice::from_ref(&line));
    let cells = first_with_log(t("panel.first"), std::slice::from_ref(&line));
    assert!(cells.ends_with(&rows[..]));
    assert!(cells.len() > rows.len());
    assert_eq!(
        text(&cells, "summary"),
        "Not checked yet Press Check part first"
    );
    // The step into the workspace clears the panel and draws the newest rows again: the same rows as after
    // a run, and `…` last when the log has more. The listener does not.
    let kept = |log: &[String]| json!(runlog::newest(log)).to_string();
    let short = [line.clone(), line.clone()];
    assert_eq!(
        runlog::newest_rows(Some(&kept(&short))),
        runlog::rows(&short)
    );
    let long = vec![line; runlog::KEEP];
    let cells = runlog::newest_rows(Some(&kept(&long)));
    let same = 2 * (runlog::NEWEST_ROWS - 1);
    assert_eq!(cells.len(), 2 * runlog::NEWEST_ROWS);
    assert_eq!(cells[..same], runlog::rows(&long)[..same]);
    assert_eq!(cells[same + 1].1, Cell::Text("…".into()));
    assert!(runlog::newest_rows(None).is_empty());
    let source = include_str!("../src/component/changed.rs");
    assert_eq!(source.matches("runlog::newest_rows(").count(), 1);
    assert!(
        source.contains("if entered {\n        let log = user_storage::get(crate::runlog::NEWEST)")
    );
}
