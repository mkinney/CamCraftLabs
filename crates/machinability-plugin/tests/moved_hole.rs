//! A hole that is moved inside the part makes the rating old (CamCraftLabs#1733): the body keeps its
//! volume, its area and its size, and only its centre of mass moves. The measures are worked out by hand
//! here; sequence-tests/moved-hole.json moves a hole, a slot and a pocket in SolidCraft.

use machinability_plugin::listen::{self, Listen};
use machinability_plugin::rated;
use serde_json::{Value, json};
use std::f64::consts::PI;

const READY: &str = "Ready to make";

/// The `inspect.measure` reply of a plate of `size` with through holes of the diameter `d` at `holes`.
fn plate(size: [f64; 3], d: f64, holes: &[[f64; 2]]) -> String {
    let [x, y, z] = size;
    let hole = PI * d * d / 4.0;
    let n = holes.len() as f64;
    let flat = x * y - n * hole;
    let centre = |k: usize| {
        let cut: f64 = holes.iter().map(|h| h[k] * hole).sum();
        (x * y * size[k] / 2.0 - cut) / flat
    };
    json!({"body_count": 1, "bodies": [{"name": "Plate", "closed": true, "volume_mm3": flat * z,
        "area_mm2": 2.0 * flat + 2.0 * (x + y) * z + n * PI * d * z,
        "center_of_mass": [centre(0), centre(1), z / 2.0],
        "bbox": {"min": [0.0, 0.0, 0.0], "max": size}}]})
    .to_string()
}

/// The plate of the issue, 60 x 40 x 8 mm, with one D6 hole.
fn one(at: [f64; 2]) -> String {
    plate([60.0, 40.0, 8.0], 6.0, &[at])
}

fn token(n: u32) -> Value {
    json!({"document_id": "d", "revision": format!("r:{n}")})
}

/// The listener's record after a check of the design that measures `reply`, with "Ready to make" on top.
fn ready(reply: &str) -> Listen {
    let rating = rated::record(&token(1), rated::fingerprint(reply), "Rated.");
    let rating = rated::with_top(rating, [READY.into(), String::new()], None);
    let all = rated::with_rating(None, &token(1), rating);
    listen::record(Some(&all), Some("d"))
}

/// Whether the design is the checked one under a new token, and the first row on top of the panel.
fn heard(state: &Listen, reply: &str) -> (bool, String) {
    let checked = listen::check(state, &token(2), || rated::shape(reply));
    let (said, shown) = listen::shown(state, checked, || None);
    let top = shown.and_then(|s| s.top).expect("a top");
    (said["stale"] == false, top[0].clone())
}

#[test]
fn a_hole_that_is_moved_takes_ready_to_make_away_and_back_again() {
    let state = ready(&one([30.0, 20.0]));
    assert_eq!(heard(&state, &one([30.0, 20.0])), (true, READY.into()));
    let (fresh, top) = heard(&state, &one([3.5, 20.0]));
    assert!(!fresh);
    assert_eq!(top, machinability_plugin::steps::unchecked()[0]);
    // Undo: the checked design is back, and its answer with it.
    assert_eq!(heard(&state, &one([30.0, 20.0])), (true, READY.into()));
}

/// Along each axis, and by little: a D2 hole that goes 0.01 mm aside in a large plate.
#[test]
fn a_small_move_of_a_small_hole_is_seen() {
    let print = |at| rated::fingerprint(&plate([200.0, 200.0, 8.0], 2.0, &[at]));
    let before = print([50.0, 50.0]);
    assert_ne!(before, print([50.01, 50.0]));
    assert_ne!(before, print([50.0, 50.01]));
    // What the last digits of a number do is no move.
    assert_eq!(before, print([50.0 + 1e-9, 50.0]));
}

/// The limit that the guide names (docs/machinability-plugin.md, "After an edit"): two equal holes that go
/// apart evenly leave each measure as it was. One of them alone is seen.
#[test]
fn holes_that_go_apart_evenly_are_the_limit_that_the_guide_names() {
    let two = |a: f64, b: f64| {
        let holes = [[a, 20.0], [b, 20.0]];
        rated::fingerprint(&plate([60.0, 40.0, 8.0], 6.0, &holes))
    };
    assert_eq!(two(20.0, 40.0), two(4.0, 56.0));
    assert_ne!(two(20.0, 40.0), two(4.0, 40.0));
}

/// A body that is not closed has no centre of mass: its other measures still tell it.
#[test]
fn a_body_without_a_centre_is_still_told_by_its_other_measures() {
    let open = |area: f64| {
        let body =
            json!({"name": "Sheet", "volume_mm3": null, "area_mm2": area, "center_of_mass": null});
        rated::fingerprint(&json!({ "bodies": [body] }).to_string())
    };
    assert!(open(10.0).is_some());
    assert_eq!(open(10.0), open(10.0));
    assert_ne!(open(10.0), open(11.0));
}
