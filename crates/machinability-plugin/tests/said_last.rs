//! What the panel said last stays when the listener runs after it (CamCraftLabs#1546): **Show jaws**
//! draws fixture bodies, which are not the rated shape, and clears the selection, so the rating's own
//! "Blue on the part" would be wrong then. A click and a step after it say again what is selected.
//! Provenance: our own tests.

use machinability_plugin::text::t;
use machinability_plugin::{listen, rated};
use serde_json::{Value, json};

const JAWS: &str = "plain jaws drawn on top, covering faces 1, 3; grip 20 mm high, 60 mm long.";

fn token(n: u32) -> Value {
    json!({"document_id": "d", "revision": format!("r:{n}")})
}

fn shape(volume: f64) -> Option<String> {
    rated::fingerprint(&json!({"bodies": [{"name": "Plate", "volume_mm3": volume}]}).to_string())
}

/// The status that the listener writes on design `d` under the token `n`, with the shape `volume`.
fn heard(ratings: &Value, n: u32, volume: f64) -> Option<String> {
    let state = listen::record(Some(ratings), Some("d"));
    listen::check(&state, &token(n), || shape(volume)).1
}

#[test]
fn the_listener_says_what_the_panel_said_last() {
    let record = rated::record(&token(1), shape(100.0), t("step.rest.blue"));
    let all = rated::with_rating(None, &token(1), record);
    let mut now = all.clone();
    let said = [JAWS, t("status.selected"), t("step.rest.blue")];
    for (n, said) in (2..).zip(said) {
        now = rated::with_status(&now, &token(n), said).expect("a rated design");
        assert_eq!(heard(&now, n, 100.0).as_deref(), Some(said), "r{n}");
        assert_eq!(heard(&now, n + 1, 100.0).as_deref(), Some(said), "r{n}");
    }
    // Only the status changes: another shape is still not the rated one.
    assert_eq!(now, all, "the same status gives the same record");
    let jaws = rated::with_status(&all, &token(2), JAWS).expect("a rated design");
    assert_eq!(heard(&jaws, 3, 90.0).as_deref(), Some(t("status.stale")));
    // Another design, or one whose rating failed, has no status to change.
    let other = json!({"document_id": "e", "revision": "r:1"});
    assert_eq!(rated::with_status(&all, &other, JAWS), None);
    let failed = rated::with_rating(Some(&all), &token(2), Value::Null);
    assert_eq!(rated::with_status(&failed, &token(2), JAWS), None);
}

/// The runs are wasm glue, so their source is held: a kept panel that is drawn on the rated shape gives
/// the listener its status, and Show jaws keeps its line with the panel, so that **Show all** draws it.
#[test]
fn every_kept_panel_gives_the_listener_its_status() {
    let step = include_str!("../src/component/step.rs");
    let drawn = step.split("fn draw_kept(").nth(1).expect("draw_kept");
    let current = drawn
        .find("if is_current(now)?")
        .expect("on the rated shape");
    let noted = drawn
        .find("note_status(now, &saved.status)?")
        .expect("the status is noted");
    let draw = drawn.find("return draw(saved)").expect("the panel");
    assert!(current < noted && noted < draw);
    let jaws = include_str!("../src/component/show_jaws.rs");
    let shown = jaws.split("fn show(").nth(1).expect("show");
    let kept = shown.find("keep_line(&line)").expect("the line is kept");
    assert!(kept < shown.find("status(&line)").expect("the line is said"));
}
