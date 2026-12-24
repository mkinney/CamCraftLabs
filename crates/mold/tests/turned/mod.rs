//! Turned parts for the tests of the demolding stretch (CamCraftLabs#961).
//! Provenance: our own geometry.

use machinability::brep::{Brep, Face};
use std::f64::consts::PI;

type P = [f64; 3];
const UP: P = [0.0, 0.0, 1.0];

/// The part turned round Z from its closed outline of (radius, height), one face for each side,
/// after `place` has moved every point.
pub fn turned(outline: &[(f64, f64)], place: impl Fn(P) -> P) -> Brep {
    let around = 60usize;
    let at = |(r, z): (f64, f64), i: usize| {
        let (s, c) = (2.0 * PI * (i % around) as f64 / around as f64).sin_cos();
        place([r * c, r * s, z])
    };
    let mut faces = Vec::new();
    for (id, a) in outline.iter().enumerate() {
        let b = outline[(id + 1) % outline.len()];
        if a.0 == 0.0 && b.0 == 0.0 {
            continue;
        }
        let (mut vertices, mut triangles) = (Vec::new(), Vec::new());
        for i in 0..around {
            let n = vertices.len();
            vertices.extend([at(*a, i), at(*a, i + 1), at(b, i + 1), at(b, i)]);
            triangles.extend([[n, n + 1, n + 2], [n, n + 2, n + 3]]);
        }
        faces.push(Face {
            id,
            kind: "other".into(),
            area: 0.0,
            normal: UP,
            origin: None,
            axis: None,
            radius: None,
            concave: None,
            tolerance: 0.0,
            vertices,
            triangles,
        });
    }
    Brep {
        volume: 0.0,
        faces,
        edges: Vec::new(),
    }
}
