//! The out-of-date mark of CamCraftLabs#566: check, edit, out of date, check again, current; and
//! the line of a successful Make mold, which stays until the design changes again (#1503).

use machinability_plugin::rated::fingerprint;
use moldability_plugin::stale::{Last, changed, kept_tab};
use serde_json::{Value, json};

const DONE: &str = "Checked.";
const STALE: &str = "The design has changed since this check: press Check part.";
const MADE: &str = "Mold made: the block, its channels and the sprue.";
const OTHER_DESIGN: &str = "This panel is not of this design: press Check part.";

fn token(id: &str, revision: u32) -> Value {
    json!({"document_id": id, "revision": format!("r{revision}")})
}

fn shape(volume: f64) -> Option<String> {
    fingerprint(&json!({"bodies": [{"name": "Body1", "volume_mm3": volume}]}).to_string())
}

#[test]
fn an_edit_marks_the_check_out_of_date_until_it_is_run_again() {
    let first = Last::new(&token("a", 1), shape(100.0), DONE).unwrap();

    // The check's own commit: a new token, the same shape.
    let (reply, status) = changed(Some(&first), &token("a", 2), || shape(100.0), || None);
    assert_eq!(reply, json!({"checked": true, "stale": false}));
    assert_eq!(status.map(|s| s.status).as_deref(), Some(DONE));

    let (reply, status) = changed(Some(&first), &token("a", 3), || shape(90.0), || None);
    assert_eq!(reply, json!({"checked": true, "stale": true}));
    assert_eq!(status.map(|s| s.status).as_deref(), Some(STALE));

    let again = Last::new(&token("a", 3), shape(90.0), DONE).unwrap();
    let (reply, status) = changed(
        Some(&again),
        &token("a", 3),
        || panic!("same token"),
        || None,
    );
    assert_eq!(reply, json!({"checked": true, "stale": false}));
    assert_eq!(status, None);
}

#[test]
fn the_record_reads_back_as_it_was_kept() {
    let last = Last::new(&token("a", 1), shape(100.0), DONE).unwrap();
    assert_eq!(Last::from_json(&last.to_json()), Some(last));
    assert_eq!(Last::from_json(&json!({})), None);
}

#[test]
fn the_molds_line_stays_until_the_design_changes_again() {
    // Make mold made the mold of shape(90) under the check of shape(100), and the record knows
    // the mold's shape and the line the panel shows for it (CamCraftLabs#1503).
    let last = Last::new(&token("a", 1), shape(100.0), DONE)
        .unwrap()
        .with_made(shape(90.0), MADE);
    // The design.changed of the mold: its shape under a new token. The line stays, not "stale".
    let (reply, shown) = changed(Some(&last), &token("a", 2), || shape(90.0), || None);
    assert_eq!(reply, json!({"checked": true, "stale": true, "mold": true}));
    assert_eq!(shown.as_ref().map(|s| s.status.as_str()), Some(MADE));
    assert!(shown.as_ref().is_some_and(|s| !s.cells.is_empty()));
    // An edit after the mold marks the panel out of date again.
    let (reply, shown) = changed(Some(&last), &token("a", 3), || shape(80.0), || None);
    assert_eq!(reply, json!({"checked": true, "stale": true}));
    assert_eq!(shown.map(|s| s.status).as_deref(), Some(STALE));
    // An undo back to the checked shape gives the check back.
    let (reply, shown) = changed(Some(&last), &token("a", 4), || shape(100.0), || None);
    assert_eq!(reply, json!({"checked": true, "stale": false}));
    assert_eq!(shown.map(|s| s.status).as_deref(), Some(DONE));
}

#[test]
fn the_molds_line_and_the_check_survive_the_keep_and_the_undo() {
    // A record of a version before Make mold had a success line has none, and reads back so.
    let old = json!({"document_id": "a", "revision": "r1", "fingerprint": "f", "status": DONE});
    let last = Last::from_json(&old).expect("reads");
    assert_eq!(last.made, None);
    assert!(!last.is_mold(&token("a", 2), Some("f")));
    // The made record survives to_json/from_json, and only its own shape counts as made.
    let made = Last::new(&token("a", 1), shape(100.0), DONE)
        .unwrap()
        .with_made(shape(90.0), MADE);
    assert_eq!(Last::from_json(&made.to_json()), Some(made.clone()));
    let now = token("a", 2);
    assert!(made.is_mold(&now, shape(90.0).as_deref()));
    assert!(!made.is_mold(&now, shape(100.0).as_deref()));
    assert!(!made.is_mold(&now, None));
    // A moved record keeps the made shape and line.
    let moved = made.moved(&token("a", 2), "Ready to make").expect("moved");
    let made = moved.made.expect("the mold");
    assert_eq!(Some(made.fingerprint), shape(90.0));
    assert_eq!(made.status, MADE);
}

#[test]
fn an_undo_gives_the_status_back() {
    let last = Last::new(&token("a", 1), shape(100.0), DONE).unwrap();
    let (_, status) = changed(Some(&last), &token("a", 4), || shape(100.0), || None);
    assert_eq!(status.map(|s| s.status).as_deref(), Some(DONE));
}

#[test]
fn another_design_and_a_shape_that_cannot_be_read_are_not_current() {
    let last = Last::new(&token("a", 1), shape(100.0), DONE).unwrap();
    let (_, status) = changed(
        Some(&last),
        &token("b", 1),
        || panic!("not measured"),
        || None,
    );
    assert_eq!(status.map(|s| s.status).as_deref(), Some(OTHER_DESIGN));
    let (_, status) = changed(Some(&last), &token("a", 2), || None, || None);
    assert_eq!(status.map(|s| s.status).as_deref(), Some(STALE));
}

#[test]
fn a_click_needs_the_checked_shape_not_the_same_design_id() {
    let last = Last::new(&token("a", 1), shape(100.0), DONE).unwrap();
    assert!(last.is_of_shape(shape(100.0).as_deref()));
    assert!(!last.is_of_shape(shape(90.0).as_deref()));
    assert!(!last.is_of_shape(None));
}

#[test]
fn with_no_check_the_panel_is_left_as_it_is() {
    let (reply, status) = changed(None, &token("a", 1), || panic!("not measured"), || None);
    assert_eq!(reply, json!({"checked": false}));
    assert_eq!(status, None);
    assert_eq!(Last::new(&Value::Null, None, DONE), None);
}

/// The record keeps the count of the tab Mold's rows, and its own key keeps the tab compact
/// (CamCraftLabs#1512): the listener's fixed fuel leaves no room to read a whole tab back that it
/// does not draw — the count empties the rows without the tab, and a click on a "+" line reads the
/// full text from the kept panel, never from the tab.
#[test]
fn the_record_keeps_the_count_and_its_key_keeps_the_tab_compact() {
    use plugin_panel::lines::{Tab, TabLine, row_count};
    let long = "A full text that the panel opens only on the line that is open.";
    let tab = Tab {
        lines: vec![
            TabLine::heading("Missing before a mold can be made:"),
            TabLine::new("No injection machine is chosen.", long),
            TabLine::new("1. Check that the mold fits", long),
        ],
        open: Some(2),
    };
    let last = Last::new(&token("a", 1), shape(100.0), DONE)
        .unwrap()
        .with_mold(&tab);
    // The record names the count of the tab's rows, not the tab: the listener empties the rows
    // beyond a stale heading without reading the tab at all.
    let record = last.to_json();
    assert_eq!(record["mold_rows"], row_count(&tab));
    assert!(record.get("mold").is_none());
    let read = Last::from_json(&record).expect("reads");
    assert_eq!(read.mold_rows, row_count(&tab));
    assert_eq!(read.mold, None);
    // The tab under its own key keeps each closed line's text without its full text, and the open
    // line with its text: the panel shows it open.
    let kept = kept_tab(&tab);
    assert_eq!(kept.lines[0].why, None);
    assert_eq!(kept.lines[1].text, "No injection machine is chosen.");
    assert_eq!(kept.lines[1].why.as_deref(), Some(""));
    assert_eq!(kept.lines[2].why.as_deref(), Some(long));
    assert_eq!(kept.open, Some(2));
}

/// The restored tab keeps the "+" of its lines (CamCraftLabs#1512): the compact tab under its own
/// key says which lines open, so the listener draws the tab as the check left it.
#[test]
fn the_restored_tab_keeps_its_plus_lines() {
    use plugin_panel::Cell;
    use plugin_panel::lines::{Tab, TabLine};
    let tab = Tab {
        lines: vec![
            TabLine::heading("Make mold builds the mold around your part:"),
            TabLine::new(
                "1. Check that the mold fits",
                "It first checks that the mold fits.",
            ),
        ],
        open: None,
    };
    let last = Last::new(&token("a", 1), shape(100.0), DONE)
        .unwrap()
        .with_mold(&tab);
    let last = Last::from_json(&last.to_json()).expect("reads");
    // The checked shape under a new token: the tab comes back from its own key, as it was.
    let shown = changed(
        Some(&last),
        &token("a", 2),
        || shape(100.0),
        || Some(kept_tab(&tab)),
    )
    .1
    .expect("shown");
    let texts: Vec<&str> = shown
        .cells
        .iter()
        .filter(|(p, _)| p.starts_with("/mold/") && p.ends_with("/text"))
        .filter_map(|(_, c)| match c {
            Cell::Text(t) => Some(t.as_str()),
            _ => None,
        })
        .collect();
    // The rows break at the panel's 28 columns, as the check's own drawing did.
    assert!(texts.contains(&"+ 1. Check that the mold"), "{texts:?}");
    assert!(texts.contains(&"fits"), "{texts:?}");
    assert!(texts.contains(&"Make mold builds the mold"), "{texts:?}");
    assert!(texts.contains(&"around your part:"), "{texts:?}");
}

/// The stale mark empties exactly the rows the kept tab had beyond the stale heading
/// (CamCraftLabs#1512): the rows are counted without building the tab's cells, and the count is
/// the count those cells would build.
#[test]
fn the_stale_mark_empties_the_rows_the_kept_tab_had() {
    use plugin_panel::Cell;
    use plugin_panel::lines::{Tab, TabLine, row_count};
    let long = "a full text that breaks into many rows of the panel, again and again, until the \
                rows of the tab are many";
    let tab = Tab {
        lines: vec![TabLine::new("1. Check that the mold fits", long)],
        open: None,
    };
    let mut last = Last::new(&token("a", 1), shape(100.0), DONE).unwrap();
    last = last.with_mold(&tab);
    let last = Last::from_json(&last.to_json()).expect("reads");
    // Another shape under a new token: the check is out of date, and the tab Mold goes with it.
    let shown = changed(Some(&last), &token("a", 2), || shape(90.0), || None)
        .1
        .expect("shown");
    let heading = Tab {
        lines: vec![TabLine::heading(STALE)],
        open: None,
    };
    let rows = row_count(&tab);
    let taken = row_count(&heading);
    let ids: Vec<&(String, Cell)> = shown
        .cells
        .iter()
        .filter(|(p, _)| p.starts_with("/mold/") && p.ends_with("/id"))
        .collect();
    assert_eq!(ids.len(), rows.max(taken));
    let empty = ids
        .iter()
        .filter(|(_, c)| matches!(c, Cell::Text(t) if t.is_empty()))
        .count();
    assert_eq!(empty, rows.saturating_sub(taken));
    // The first row of the table is the stale heading.
    let first = shown
        .cells
        .iter()
        .find(|(p, _)| p == "/mold/0/text")
        .map(|(_, c)| match c {
            Cell::Text(t) => t.clone(),
            _ => String::new(),
        })
        .expect("a text cell");
    assert!(first.starts_with("The design has changed"), "{first}");
}
