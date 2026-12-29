//! The out-of-date mark of CamCraftLabs#566: check, edit, out of date, check again, current; and
//! the line of a successful Make mold, which stays until the design changes again (#1503).

use machinability_plugin::rated::fingerprint;
use moldability_plugin::stale::{self, Last, changed};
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
    let (reply, status) = changed(Some(&first), &token("a", 2), || shape(100.0));
    assert_eq!(reply, json!({"checked": true, "stale": false}));
    assert_eq!(status.map(|s| s.status).as_deref(), Some(DONE));

    let (reply, status) = changed(Some(&first), &token("a", 3), || shape(90.0));
    assert_eq!(reply, json!({"checked": true, "stale": true}));
    assert_eq!(status.map(|s| s.status).as_deref(), Some(STALE));

    let again = Last::new(&token("a", 3), shape(90.0), DONE).unwrap();
    let (reply, status) = changed(Some(&again), &token("a", 3), || panic!("same token"));
    assert_eq!(reply, json!({"checked": true, "stale": false}));
    assert_eq!(status.map(|s| s.status).as_deref(), Some(DONE));
}

/// A design opened while the workspace stays open has no check of its own: the first page stands,
/// with the settings the check will take, and not the line of the other design's panel
/// (CamCraftLabs#1515, the fourth window test's row 7).
#[test]
fn a_design_without_its_own_check_gets_the_first_page() {
    let last = Last::new(&token("a", 1), shape(100.0), DONE).unwrap();
    assert!(
        stale::unchecked(Some(&last), &token("b", 1)),
        "another design's record"
    );
    assert!(
        !stale::unchecked(Some(&last), &token("a", 1)),
        "its own record"
    );
    assert!(stale::unchecked(None, &token("b", 1)), "no record");
}

/// Back from another design the token can still be that of the check, and the panel says then that it is
/// not of this design (CamCraftLabs#1546): the check stands again.
#[test]
fn back_from_another_design_the_check_stands_again() {
    let last = Last::new(&token("a", 1), shape(100.0), DONE).unwrap();
    let (_, shown) = changed(Some(&last), &token("b", 1), || panic!("not measured"));
    assert_eq!(shown.map(|s| s.status).as_deref(), Some(OTHER_DESIGN));
    let (_, shown) = changed(Some(&last), &token("a", 1), || panic!("same token"));
    let shown = shown.expect("written again");
    assert_eq!(shown.status, DONE);
    assert!(!shown.cells.is_empty());
}

/// A record of the version before the rows keeps sentences: they are broken when it is read.
#[test]
fn the_sentences_of_an_older_record_become_rows() {
    let said = "The mold is ready to be made when a machine is chosen.";
    let old = json!({"document_id": "a", "revision": "r1", "fingerprint": "f", "status": DONE,
        "top": ["Can be made", "2 to consider"], "on": "step-fix",
        "step": [[false, "Step 1 of 2"], [true, said]], "say": [[said], [], []], "made": null});
    let last = Last::parse(&old.to_string()).expect("reads");
    assert_eq!(last.top[0], "Can be made");
    let rows: Vec<&str> = last.step.iter().map(|(_, row)| row.as_str()).collect();
    assert!(rows.len() > 3, "{rows:?}");
    assert_eq!(rows.join(" "), format!("Step 1 of 2 {said}"));
    assert_eq!(last.say[0].join(" "), said);
    let whole = |row: &str| plugin_panel::width::of(row) <= plugin_panel::WIDTH;
    assert!(rows.iter().all(|r| whole(r)) && last.say[0].iter().all(|r| whole(r)));
    assert_eq!(Last::parse(&last.to_json().to_string()), Some(last));
}

#[test]
fn the_record_reads_back_as_it_was_kept() {
    let last = Last::new(&token("a", 1), shape(100.0), DONE).unwrap();
    for last in [last.clone(), last.with_made(shape(90.0), MADE)] {
        assert_eq!(Last::from_json(&last.to_json()), Some(last.clone()));
        assert_eq!(Last::parse(&last.to_json().to_string()), Some(last));
    }
    assert_eq!(Last::from_json(&json!({})), None);
    // The text of a version without a field reads as its value does.
    let old = json!({"document_id": "a", "revision": "r1", "fingerprint": "f", "status": DONE});
    assert!(Last::from_json(&old).is_some());
    assert_eq!(Last::parse(&old.to_string()), Last::from_json(&old));
    assert_eq!((Last::parse("{}"), Last::parse("no JSON")), (None, None));
}

#[test]
fn the_molds_line_stays_until_the_design_changes_again() {
    // Make mold made the mold of shape(90) under the check of shape(100), and the record knows
    // the mold's shape and the line the panel shows for it (CamCraftLabs#1503).
    let last = Last::new(&token("a", 1), shape(100.0), DONE)
        .unwrap()
        .with_made(shape(90.0), MADE);
    // The design.changed of the mold: its shape under a new token. The line stays, not "stale".
    let (reply, shown) = changed(Some(&last), &token("a", 2), || shape(90.0));
    assert_eq!(reply, json!({"checked": true, "stale": true, "mold": true}));
    assert_eq!(shown.as_ref().map(|s| s.status.as_str()), Some(MADE));
    assert!(shown.as_ref().is_some_and(|s| !s.cells.is_empty()));
    // An edit after the mold marks the panel out of date again.
    let (reply, shown) = changed(Some(&last), &token("a", 3), || shape(80.0));
    assert_eq!(reply, json!({"checked": true, "stale": true}));
    assert_eq!(shown.map(|s| s.status).as_deref(), Some(STALE));
    // An undo back to the checked shape gives the check back, and its status says that the
    // check is back rather than repeating the line of the check (CamCraftLabs#1546).
    let (reply, shown) = changed(Some(&last), &token("a", 4), || shape(100.0));
    assert_eq!(reply, json!({"checked": true, "stale": false}));
    assert_eq!(
        shown.map(|s| s.status).as_deref(),
        Some(moldability_plugin::text::t("status.check_back"))
    );
}

#[test]
fn an_undo_of_the_mold_does_not_say_that_the_place_is_blue() {
    // CamCraftLabs#1546: the check's status can say that the place of the step is blue on the
    // part; after the Undo of Make mold nothing is selected, so the status does not say it.
    let blue = moldability_plugin::text::t("step.rest.blue").to_string();
    let last = Last::new(&token("a", 1), shape(100.0), &blue)
        .unwrap()
        .with_made(shape(90.0), MADE);
    let (reply, shown) = changed(Some(&last), &token("a", 2), || shape(100.0));
    assert_eq!(reply, json!({"checked": true, "stale": false}));
    let back = moldability_plugin::text::t("status.check_back");
    assert_eq!(
        shown.as_ref().map(|s| s.status.as_str()),
        Some(back),
        "the undo of the mold"
    );
    assert_ne!(
        shown.as_ref().map(|s| s.status.as_str()),
        Some(blue.as_str()),
        "nothing is blue after the undo"
    );
    // A click on a finding, or a step drawn again, after the undo selects faces: the listener
    // keeps what that said, under its own token and under the new one that the click gives.
    for said in ["status.clicked", "step.rest.blue"].map(moldability_plugin::text::t) {
        let clicked = last.clone().moved(&token("a", 3), said).unwrap();
        assert!(clicked.made.is_some(), "a redo is still the mold");
        for revision in [3, 4] {
            let (_, shown) = changed(Some(&clicked), &token("a", revision), || shape(100.0));
            assert_eq!(
                shown.map(|s| s.status).as_deref(),
                Some(said),
                "r{revision}"
            );
        }
    }
    // Without a mold the undo gives the check's own status back.
    let plain = Last::new(&token("a", 1), shape(100.0), &blue).unwrap();
    let (_, shown) = changed(Some(&plain), &token("a", 2), || shape(100.0));
    assert_eq!(shown.map(|s| s.status).as_deref(), Some(blue.as_str()));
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
    let (_, status) = changed(Some(&last), &token("a", 4), || shape(100.0));
    assert_eq!(status.map(|s| s.status).as_deref(), Some(DONE));
}

#[test]
fn another_design_and_a_shape_that_cannot_be_read_are_not_current() {
    let last = Last::new(&token("a", 1), shape(100.0), DONE).unwrap();
    let (_, status) = changed(Some(&last), &token("b", 1), || panic!("not measured"));
    assert_eq!(status.map(|s| s.status).as_deref(), Some(OTHER_DESIGN));
    let (_, status) = changed(Some(&last), &token("a", 2), || None);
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
    let (reply, status) = changed(None, &token("a", 1), || panic!("not measured"));
    assert_eq!(reply, json!({"checked": false}));
    assert_eq!(status, None);
    assert_eq!(Last::new(&Value::Null, None, DONE), None);
}
