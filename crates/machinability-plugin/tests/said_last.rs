//! What the panel said last stays when the listener runs after it (CamCraftLabs#1546): **Show jaws**
//! draws fixture bodies, which are not the rated shape, and clears the selection, so the rating's own
//! "Blue on the part" would be wrong then. A click and a step after it say again what is selected.
//! The jaws' own line is marked: it stands only while a fixture body is there, and an Undo that takes
//! the jaws away leaves the rating's plain line (CamCraftLabs#1546, the fourth window test).
//! Provenance: our own tests.

use machinability_plugin::text::t;
use machinability_plugin::{listen, rated};
use serde_json::{Value, json};

const JAWS: &str = "plain jaws drawn on top, covering faces 1, 3; grip 20 mm high, 60 mm long.";

fn token(n: u32) -> Value {
    json!({"document_id": "d", "revision": format!("r:{n}")})
}

/// The design's shape now: one body of `volume`, and a drawn jaw when `jaws`.
fn shape(volume: f64, jaws: bool) -> Option<rated::Shape> {
    let mut bodies = vec![json!({"name": "Plate", "volume_mm3": volume})];
    if jaws {
        bodies.push(json!({"name": "Fixture: fixed jaw", "volume_mm3": 1.0}));
    }
    rated::shape(&json!({"bodies": bodies}).to_string())
}

/// The status that the listener writes on design `d` under the token `n`, with the shape `volume`.
fn heard(ratings: &Value, n: u32, volume: f64, jaws: bool) -> Option<String> {
    let state = listen::record(Some(ratings), Some("d"));
    listen::check(&state, &token(n), || shape(volume, jaws)).1
}

/// The ratings of design `d` with `status` noted as what its panel said last, marked for the jaws
/// when `jaws`.
fn noted(all: &Value, n: u32, status: &str, jaws: bool) -> Value {
    rated::with_status(all, &token(n), status, jaws).expect("a rated design")
}

#[test]
fn the_listener_says_what_the_panel_said_last() {
    let record = rated::record(
        &token(1),
        shape(100.0, false).and_then(|s| s.fingerprint),
        t("step.rest.blue"),
    );
    let all = noted(
        &rated::with_rating(None, &token(1), record),
        1,
        t("step.rest.blue"),
        false,
    );
    let mut now = all.clone();
    let said = [JAWS, t("status.selected"), t("step.rest.blue")];
    for (n, said) in (2..).zip(said) {
        now = noted(&now, n, said, false);
        assert_eq!(heard(&now, n, 100.0, false).as_deref(), Some(said), "r{n}");
        assert_eq!(
            heard(&now, n + 1, 100.0, false).as_deref(),
            Some(said),
            "r{n}"
        );
    }
    // Only the status changes: another shape is still not the rated one.
    assert_eq!(now, all, "the same status gives the same record");
    let jaws = noted(&all, 2, JAWS, false);
    assert_eq!(
        heard(&jaws, 3, 90.0, false).as_deref(),
        Some(t("status.stale"))
    );
    // Another design, or one whose rating failed, has no status to change.
    let other = json!({"document_id": "e", "revision": "r:1"});
    assert_eq!(rated::with_status(&all, &other, JAWS, false), None);
    let failed = rated::with_rating(Some(&all), &token(2), Value::Null);
    assert_eq!(rated::with_status(&failed, &token(2), JAWS, false), None);
}

/// The jaws' line is marked when **Show jaws** notes it: it stands while a fixture body is there,
/// under its own token and under a newer one, and an Undo that takes the jaws away leaves the
/// rating's plain line (CamCraftLabs#1546).
#[test]
fn the_jaws_line_drops_when_no_jaw_is_drawn() {
    let record = rated::record(
        &token(1),
        shape(100.0, false).and_then(|s| s.fingerprint),
        t("status.rated"),
    );
    let all = noted(
        &rated::with_rating(None, &token(1), record),
        1,
        t("status.rated"),
        false,
    );
    let jaws = noted(&all, 2, JAWS, true);
    // The jaws are drawn: the line stands, under the rated token and under a newer one.
    assert_eq!(heard(&jaws, 1, 100.0, true).as_deref(), Some(JAWS), "r1");
    assert_eq!(heard(&jaws, 2, 100.0, true).as_deref(), Some(JAWS), "r2");
    assert_eq!(heard(&jaws, 3, 100.0, true).as_deref(), Some(JAWS), "r3");
    // An Undo takes the jaws away: the rating's plain line stands instead, also under a new token.
    assert_eq!(
        heard(&jaws, 4, 100.0, false).as_deref(),
        Some(t("status.rated")),
        "r4"
    );
    // A shape that is not the rated one is stale whatever the bodies are.
    assert_eq!(
        heard(&jaws, 4, 90.0, false).as_deref(),
        Some(t("status.stale"))
    );
    // A status without the mark stands whatever the bodies are.
    let plain = noted(&all, 2, t("step.rest.blue"), false);
    assert_eq!(
        heard(&plain, 3, 100.0, false).as_deref(),
        Some(t("step.rest.blue"))
    );
}

/// The runs are wasm glue, so their source is held: a kept panel that is drawn on the rated shape gives
/// the listener its status, Show jaws keeps its line with the panel marked as the jaws' own, so that
/// **Show all** draws it, and the kept steps say to look at the tab All when the selection is gone.
#[test]
fn every_kept_panel_gives_the_listener_its_status() {
    let step = include_str!("../src/component/step.rs");
    let drawn = step
        .split("fn draw_kept_with(")
        .nth(1)
        .expect("draw_kept_with");
    let current = drawn
        .find("if is_current(now)?")
        .expect("on the rated shape");
    let noted = drawn
        .find("note_status(now, &saved.status, jaws)?")
        .expect("the status is noted");
    let draw = drawn.find("return draw(saved)").expect("the panel");
    assert!(current < noted && noted < draw);
    let jaws = include_str!("../src/component/show_jaws.rs");
    let shown = jaws.split("fn show(").nth(1).expect("show");
    let kept = shown.find("keep_line(&line)").expect("the line is kept");
    let said = shown
        .find("status_with(&line, true)")
        .expect("the line is said with the jaws' mark");
    assert!(kept < said);
    let keep = jaws.split("fn keep_line(").nth(1).expect("keep_line");
    let unblue = keep
        .find("places::unblue")
        .expect("the steps say to look at the tab All");
    let kept_file = keep.find("keep(&now, &saved)").expect("the panel is kept");
    assert!(unblue < kept_file);
}
