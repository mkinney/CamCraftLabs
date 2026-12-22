//! A step up to a wall just under the thick limit of the normal samples (review of CamCraftLabs#977): the
//! finer samples of MOLD-WALL-UNIFORM have a lower limit of their own, which lost the step.
//! Provenance: our own test part, built here from its corner points.

use machinability::brep::Brep;
use mold::Settings;
use serde_json::{Value, json};

/// A plate of 100 x 100 mm, 2 mm thick up to x = 75 and `thick` mm from there.
fn plate(thick: f64) -> Brep {
    let outline = [
        [0.0, 0.0],
        [75.0, 0.0],
        [100.0, 0.0],
        [100.0, thick],
        [75.0, thick],
        [75.0, 2.0],
        [0.0, 2.0],
    ];
    let mut faces: Vec<Value> = Vec::new();
    let mut face = |corners: Vec<[f64; 3]>, normal: [f64; 3], area: f64| {
        let id = faces.len();
        faces.push(
            json!({"id": id, "kind": "plane", "area": area, "normal": normal,
            "origin": corners[0], "axis": null, "radius": null, "concave": null,
            "vertices": corners, "triangles": [[0, 1, 2], [0, 2, 3]]}),
        );
    };
    for k in 0..outline.len() {
        let ([x, z], [u, w]) = (outline[k], outline[(k + 1) % outline.len()]);
        let long = (u - x).hypot(w - z);
        let normal = [(w - z) / long, 0.0, (x - u) / long];
        let corners = vec![[x, 100.0, z], [u, 100.0, w], [u, 0.0, w], [x, 0.0, z]];
        face(corners, normal, 100.0 * long);
    }
    for (y, n) in [(0.0, -1.0), (100.0, 1.0)] {
        for (x, u, z) in [(0.0, 75.0, 2.0), (75.0, 100.0, thick)] {
            let mut corners = vec![[x, y, 0.0], [u, y, 0.0], [u, y, z], [x, y, z]];
            if n > 0.0 {
                corners.reverse();
            }
            face(corners, [0.0, n, 0.0], (u - x) * z);
        }
    }
    let volume = 100.0 * (75.0 * 2.0 + 25.0 * thick);
    Brep::from_json(&json!({"volume": volume, "faces": faces, "edges": []}).to_string())
        .expect("the plate reads")
}

#[test]
fn a_step_just_under_the_thick_limit_is_reported() {
    let settings = Settings {
        pull: [0.0, 0.0, 1.0],
        ..Settings::default()
    };
    let c = mold::check("plate", &plate(4.05), &settings).expect("the plate checks");
    let found = c.report.findings.iter();
    let steps: Vec<_> = found
        .filter(|f| f.rule_id == "MOLD-WALL-UNIFORM")
        .filter_map(|f| f.why.measured.as_deref())
        .collect();
    assert_eq!(steps.len(), 1, "{steps:?}");
    assert!(steps[0].starts_with("change 2.05 mm"), "{steps:?}");
}
