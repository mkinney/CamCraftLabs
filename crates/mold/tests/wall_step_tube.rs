//! A short taper in the bore of a tube (triage of CamCraftLabs#977): only the normal samples show it,
//! from two points on different flats of the curved face, so a test on one flat lost it.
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
