//! A short taper in the bore of a tube keeps its MOLD-WALL-UNIFORM row (triage of
//! CamCraftLabs#977): the step lies on the curved bore, seen from points on different flats of the
//! 64-flat mesh. A taper the rule permits must give no finding (CamCraftLabs#1060), and one over
//! the limit still must. Provenance: our own test parts, built here from their profiles.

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

/// The wall goes from 1 to 1.35 mm over 0.6 mm, a taper of 1.7 : 1 the rule does not permit. Its
/// read on the 64 flats comes out 8 % over the limit, outside the tolerance of the read
/// (CamCraftLabs#1060), so it keeps its row. The tube of the #977 triage went from 1 to 1.3 mm;
/// its step read only 1.4 % over the limit, inside that tolerance, so it gives no finding now.
#[test]
fn a_short_taper_in_a_bore_keeps_its_row() {
    let (low, high) = (4.774, 5.374);
    let tube = turned(&[
        [7.0, 0.0],
        [8.0, 0.0],
        [8.0, 16.0],
        [6.65, 16.0],
        [6.65, high],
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

/// The bore of a tube of 16 mm outside diameter, 16 mm high: the bore wall goes from 7.0 mm at
/// `low` to 6.6 mm at 5.88. At `low` = 4.66 the taper is 1.22/0.4 to 1, the 3.05 : 1 of the
/// issue's example that the rule permits; at `low` = 4.72 it is 1.16/0.4 to 1, 2.9 : 1.
fn bore_tube(low: f64) -> Brep {
    turned(&[
        [7.0, 0.0],
        [8.0, 0.0],
        [8.0, 16.0],
        [6.6, 16.0],
        [6.6, 5.88],
        [7.0, low],
    ])
}

fn uniforms(low: f64) -> Vec<String> {
    let settings = Settings {
        material: "abs".into(),
        ..Settings::default()
    };
    let c = mold::check("tube", &bore_tube(low), &settings).expect("the tube checks");
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-WALL-UNIFORM")
        .map(|f| f.why.text.clone())
        .collect()
}

/// A taper of 3.05 : 1 is over the 3 : 1 limit, so the rule permits it; the read of a flat of the
/// curved bore can come out a little steeper than the true taper (CamCraftLabs#1060).
#[test]
fn a_permitted_taper_of_a_small_tube_gives_no_finding() {
    let found = uniforms(4.66);
    assert!(found.is_empty(), "{found:?}");
}

/// The same tube with the taper at 2.9 : 1, over the limit by 3.4 %, keeps its finding with the
/// tolerance of the read (CamCraftLabs#1060).
#[test]
fn a_taper_over_the_limit_still_gives_a_finding() {
    let found = uniforms(4.72);
    assert!(!found.is_empty(), "the 2.9 : 1 taper gives no finding");
}
