//! A short taper in the bore of a tube (triage of CamCraftLabs#977): only the normal samples show it,
//! from two points on different flats of the curved face, so a test on one flat lost it.
//! A taper that the rule permits gives no row, although a ray near the edge of a flat reads it a little
//! steeper (CamCraftLabs#1060).
//! Provenance: our own test part, built here from its profile.

use machinability::brep::Brep;
use machinability::geom::{V, cross, len, sub};
use mold::Settings;
use serde_json::{Value, json};
use std::f64::consts::TAU;

/// The flats of each turned face.
const FLATS: usize = 64;

/// The closed profile of (radius, height) points turned about Z.
fn turned(profile: &[[f64; 2]]) -> Brep {
    turned_with::<FLATS>(profile)
}

/// The same with a number of flats of its own.
fn turned_with<const FLATS: usize>(profile: &[[f64; 2]]) -> Brep {
    let at = |[r, z]: [f64; 2], k: usize| -> V {
        let (s, c) = ((k % FLATS) as f64 / FLATS as f64 * TAU).sin_cos();
        [r * c, r * s, z]
    };
    let face = |i: usize| -> Value {
        let (a, b) = (profile[i], profile[(i + 1) % profile.len()]);
        let flat = |k| [at(a, k), at(a, k + 1), at(b, k + 1), at(b, k)];
        let vertices: Vec<V> = (0..FLATS).flat_map(flat).collect();
        let two = |k: usize| [[0, 1, 2], [0, 2, 3]].map(|t: [usize; 3]| t.map(|c| 4 * k + c));
        let triangles: Vec<[usize; 3]> = (0..FLATS).flat_map(two).collect();
        let area = |t: &[usize; 3]| {
            let [a, b, c] = t.map(|c| vertices[c]);
            len(cross(sub(b, a), sub(c, a))) / 2.0
        };
        let kind = if a[1] == b[1] {
            "plane"
        } else if a[0] == b[0] {
            "cylinder"
        } else {
            "cone"
        };
        json!({"id": i, "kind": kind, "area": triangles.iter().map(area).sum::<f64>(),
            "normal": [0.0, 0.0, if a[1] == 0.0 { -1.0 } else { 1.0 }], "origin": [0.0, 0.0, a[1]],
            "axis": [0.0, 0.0, 1.0], "radius": (kind == "cylinder").then_some(a[0]),
            "concave": b[1] < a[1], "vertices": vertices, "triangles": triangles})
    };
    let faces: Vec<Value> = (0..profile.len()).map(face).collect();
    Brep::from_json(&json!({"volume": 400.0, "faces": faces, "edges": []}).to_string())
        .expect("the tube reads")
}

/// The wall goes from 1 to 1.3 mm over 0.6 mm, and the rule asks for 0.9 mm.
#[test]
fn a_short_taper_in_a_bore_keeps_its_row() {
    let (low, high) = (4.774, 5.374);
    let tube = turned(&[
        [7.0, 0.0],
        [8.0, 0.0],
        [8.0, 16.0],
        [6.7, 16.0],
        [6.7, high],
        [7.0, low],
    ]);
    let settings = Settings {
        material: "abs".into(),
        ..Settings::default()
    };
    let c = mold::check("tube", &tube, &settings).expect("the tube checks");
    let mut found = c.report.findings.iter().map(|f| f.rule_id.as_str());
    assert!(found.any(|id| id == "MOLD-WALL-UNIFORM"));
}

/// A tube 16 mm high and `outside` mm in radius (`draft` mm more at the top), whose bore goes from the
/// radius `low.0` at the height `low.1` to `high`: the measured texts of its MOLD-WALL-UNIFORM rows.
fn rows(outside: f64, draft: f64, low: (f64, f64), high: (f64, f64)) -> Vec<String> {
    let tube = turned(&[
        [low.0, 0.0],
        [outside, 0.0],
        [outside + draft, 16.0],
        [high.0, 16.0],
        [high.0, high.1],
        [low.0, low.1],
    ]);
    let c = mold::check("tube", &tube, &Settings::default()).expect("the tube checks");
    let found = c.report.findings.iter();
    let found = found.filter(|f| f.rule_id == "MOLD-WALL-UNIFORM");
    found
        .map(|f| f.why.measured.clone().unwrap_or_default())
        .collect()
}

/// The tube of CamCraftLabs#1060: 0.4 mm over 1.22 mm is 3.05 : 1, and the limit is 3 : 1.
#[test]
fn a_permitted_taper_of_a_small_tube_gives_no_row() {
    let found = rows(8.0, 0.0, (7.0, 4.66), (6.6, 5.88));
    assert!(found.is_empty(), "{found:?}");
}

/// The review of CamCraftLabs#1067: 0.32 mm over 0.928 mm is 2.9 : 1. The samples read it less than
/// 2 % over the limit, so a tolerance on what they read would lose it.
#[test]
fn a_taper_just_over_the_limit_keeps_its_row() {
    let found = rows(8.0, 0.0, (7.0, 4.93), (6.68, 5.858));
    assert!(!found.is_empty());
}

/// Tapers on each side of the limit, at eight heights: 3.02 : 1 never gives a row, and 2.98 : 1 gives
/// one wherever the samples meet it. No line of the part gives its axis when the outside has a draft.
#[test]
fn the_limit_is_sharp_at_every_height() {
    for draft in [0.0, 0.16] {
        // The draft makes the wall thicker by 0.01 mm for each mm up.
        let at = |ratio: f64, k: u32| {
            let (z, up) = (4.5 + 0.17 * f64::from(k), 0.4 * ratio);
            let bore = 7.0 - 0.4 + draft / 16.0 * up;
            rows(8.0, draft, (7.0, z), (bore, z + up))
        };
        let permitted: Vec<String> = (0..8).flat_map(|k| at(3.02, k)).collect();
        assert!(permitted.is_empty(), "draft {draft}: {permitted:?}");
        let steep = (0..8).filter(|&k| !at(2.98, k).is_empty()).count();
        assert!(steep >= 6, "draft {draft}: {steep} of 8");
    }
}

/// The second review of CamCraftLabs#1067: the wall goes from 1 to 1.22 mm at a shoulder outside, at
/// once or over 0.33 mm. The two samples are on the two sides of it, on surfaces 0.22 mm apart.
#[test]
fn a_shoulder_between_two_cylinders_keeps_its_row() {
    for (z, run) in [(5.37, 0.0), (5.2, 0.33)] {
        let tube = turned_with::<32>(&[
            [4.0, 0.0],
            [5.0, 0.0],
            [5.0, z],
            [5.22, z + run],
            [5.22, 16.0],
            [4.0, 16.0],
        ]);
        let c = mold::check("tube", &tube, &Settings::default()).expect("the tube checks");
        let mut found = c.report.findings.iter().map(|f| f.rule_id.as_str());
        assert!(found.any(|id| id == "MOLD-WALL-UNIFORM"), "{z} {run}");
    }
}
