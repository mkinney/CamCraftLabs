//! The out-of-date mark of CamCraftLabs#566: check, edit, out of date, check again, current.

use machinability_plugin::rated::fingerprint;
use moldability_plugin::stale::{Last, changed};
use serde_json::{Value, json};

const DONE: &str = "Checked.";
const STALE: &str = "The design has changed since this check: press Check part.";
const OTHER_DESIGN: &str = "The panel shows another design's check: press Check part.";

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
    assert_eq!(status, None);
}

#[test]
fn the_record_reads_back_as_it_was_kept() {
    let last = Last::new(&token("a", 1), shape(100.0), DONE).unwrap();
    assert_eq!(Last::from_json(&last.to_json()), Some(last));
    assert_eq!(Last::from_json(&json!({})), None);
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
