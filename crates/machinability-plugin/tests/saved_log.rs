//! **Save the log to a file** on a design without a current check (CamCraftLabs#1602): the check of the other
//! design stays the current one, and the line that names the file stays in sight when the listeners run after
//! the press. The whole way through the real host is sequence-tests/log-on-another-design.json.
//! Provenance: our own tests.

use machinability_plugin::jaws_line::JawsLine;
use machinability_plugin::report::Cell;
use machinability_plugin::text::t;
use machinability_plugin::unrated::{line_of, said, status_rows};
use machinability_plugin::{listen, lists, rated};
use serde_json::{Value, json};

const SAVED: &str = "The log is saved.";

fn token(id: &str) -> Value {
    json!({"document_id": id, "revision": "r:1"})
}

fn shape(id: &str) -> rated::Shape {
    rated::Shape {
        fingerprint: id.into(),
        ..Default::default()
    }
}

/// A was checked, then B, and the user is back on A: the ratings and the listener's record.
fn two_rated() -> (Value, listen::Listen) {
    let rate = |all: Option<&Value>, id: &str| {
        let record = rated::record(&token(id), Some(id.into()), t("status.rated"));
        rated::with_rating(all, &token(id), record)
    };
    let all = rate(Some(&rate(None, "a")), "b");
    let state = listen::record(Some(&all), Some("b"));
    (all, state)
}

#[test]
fn the_check_of_the_other_design_stays_current() {
    let (all, state) = two_rated();
    // The press on A keeps its line beside the rating of B, and does not take the way that ends it.
    assert!(state.is_of_other(&token("a")) && !state.is_of_other(&token("b")));
    let (reply, status) = listen::check(&state, &token("b"), || Some(shape("b")));
    assert_eq!(reply, json!({"rated": true, "stale": false}));
    assert_eq!(status.as_deref(), Some(t("status.rated")));
    // What the press did before: A became the design that shows, without a rating, and B had to be checked again.
    let dropped = rated::with_rating(Some(&all), &token("a"), Value::Null);
    let before = listen::record(Some(&dropped), Some("a"));
    let (reply, _) = listen::check(&before, &token("b"), || Some(shape("b")));
    assert_eq!(reply["state"], "other_design");
    // Without a current rating there is nothing to keep, and the first page says the line.
    assert!(!before.is_of_other(&token("a")) && !before.is_of_other(&token("b")));
}

#[test]
fn the_line_is_said_again_on_its_own_design_alone() {
    let kept = said(&token("a"), SAVED, None, None);
    assert_eq!(line_of(Some(&kept), &token("a")), Some(SAVED));
    assert_eq!(line_of(Some(&kept), &token("b")), None);
    assert_eq!(line_of(Some(&kept), &Value::Null), None);
    assert_eq!(line_of(None, &token("a")), None);
    let nowhere = said(&Value::Null, SAVED, None, None);
    assert_eq!(line_of(Some(&nowhere), &Value::Null), None);
    // A line about the shape or the jaws must be measured first, for which this listener has no fuel.
    let shaped = said(&token("a"), SAVED, Some(&shape("a")), None);
    assert_eq!(line_of(Some(&shaped), &token("a")), None);
    let jaws = JawsLine::new(SAVED, &["Fixture: jaw".to_string()], None);
    let jaws = said(&token("a"), SAVED, None, Some(&jaws));
    assert_eq!(line_of(Some(&jaws), &token("a")), None);
}

/// A long path takes more rows than a status has at least; the second listener leaves them alone on A.
#[test]
fn the_second_listener_does_not_cut_a_long_line() {
    let (_, state) = two_rated();
    let line = "The log is saved in a folder with a long name. ".repeat(8);
    let kept = said(&token("a"), &line, None, None);
    assert!(status_rows(Some(&kept)) > 5);
    let status = |id: &str| {
        let cells = lists::heard(&state, &token(id), Some(&kept), (None, None, None));
        let own = |(path, cell): &&(String, Cell)| {
            path.starts_with("/status/") && *cell == Cell::Text(String::new())
        };
        cells.iter().filter(own).count()
    };
    assert_eq!(status("a"), 0);
    assert!(status("c") > 0);
}

/// The glue is only in the WebAssembly build, so its source is held here.
#[test]
fn the_glue_keeps_the_line_and_says_it_again() {
    let clicks = include_str!("../src/component/clicks.rs");
    assert!(clicks.contains("super::lists::say(&token()?, &line, &lines)?;"));
    let lists = include_str!("../src/component/lists.rs");
    let say = lists.split("fn say(").nth(1).expect("say");
    let say = say.split("\n}\n").next().expect("its end");
    assert!(say.contains("if !step::listened()?.is_of_other(now) {\n        return status(line);"));
    assert!(say.contains("unrated::said(now, line, None, None)"));
    // Neither the shown design nor a rating is stored on the way.
    assert!(!say.contains("shown(") && !say.contains("store_rating") && !say.contains("forget"));
    let changed = include_str!("../src/component/changed.rs");
    assert!(changed.contains("shown.status = line.into();"));
}
