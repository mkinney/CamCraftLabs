//! A plate along Y with a profile of steps and tapers on its top, and the MOLD-WALL-VAR findings
//! of a part, for the wall-variation tests (CamCraftLabs#1035, #1053, #1063).
//! Provenance: our own test geometry.

use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, len, sub};
use mold::Settings;

/// A plate from `a` to `b` along Y, flat below at z 0, whose top goes through the (x, z) points.
/// Two points with the same x make a step.
pub fn plate(top: &[[f64; 2]], (a, b): (f64, f64)) -> Brep {
    let mut faces: Vec<Face> = Vec::new();
    let mut face = |quads: &[[V; 4]]| {
        let mut f = Face {
            id: faces.len(),
            kind: "plane".into(),
            area: 0.0,
            normal: [0.0, 0.0, 1.0],
            origin: None,
            axis: None,
            radius: None,
            concave: None,
            tolerance: 0.0,
            vertices: Vec::new(),
            triangles: Vec::new(),
        };
        for q in quads {
            let at = f.vertices.len();
            f.vertices.extend(q);
            f.triangles.push([at, at + 1, at + 2]);
            f.triangles.push([at, at + 2, at + 3]);
            f.area += len(cross(sub(q[2], q[0]), sub(q[3], q[1]))) / 2.0;
        }
        faces.push(f);
    };
    let (l, r) = (top[0], top[top.len() - 1]);
    face(&[[
        [l[0], a, 0.0],
        [l[0], b, 0.0],
        [r[0], b, 0.0],
        [r[0], a, 0.0],
    ]]);
    for w in top.windows(2) {
        let (p, q) = (w[0], w[1]);
        face(&[[
            [p[0], a, p[1]],
            [q[0], a, q[1]],
            [q[0], b, q[1]],
            [p[0], b, p[1]],
        ]]);
    }
    face(&[[
        [l[0], a, 0.0],
        [l[0], a, l[1]],
        [l[0], b, l[1]],
        [l[0], b, 0.0],
    ]]);
    face(&[[
        [r[0], a, 0.0],
        [r[0], b, 0.0],
        [r[0], b, r[1]],
        [r[0], a, r[1]],
    ]]);
    let runs = || top.windows(2).filter(|w| w[0][0] < w[1][0]);
    let front: Vec<[V; 4]> = runs()
        .map(|w| (w[0], w[1]))
        .map(|(p, q)| {
            [
                [p[0], a, 0.0],
                [q[0], a, 0.0],
                [q[0], a, q[1]],
                [p[0], a, p[1]],
            ]
        })
        .collect();
    let rear: Vec<[V; 4]> = runs()
        .map(|w| (w[0], w[1]))
        .map(|(p, q)| {
            [
                [p[0], b, 0.0],
                [p[0], b, p[1]],
                [q[0], b, q[1]],
                [q[0], b, 0.0],
            ]
        })
        .collect();
    face(&front);
    face(&rear);
    Brep {
        volume: 1.0,
        faces,
        edges: Vec::new(),
    }
}

/// The measured texts of the MOLD-WALL-VAR findings of `part`.
pub fn measured(part: &Brep, material: &str, spacing: f64) -> Vec<String> {
    let s = Settings {
        material: material.into(),
        spacing,
        ..Settings::default()
    };
    let c = mold::check("part", part, &s).expect("check");
    let found = c.report.findings.iter();
    found
        .filter(|f| f.rule_id == "MOLD-WALL-VAR")
        .map(|f| f.why.measured.clone().unwrap_or_default())
        .collect()
}
