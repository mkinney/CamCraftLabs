//! A part turned from one closed outline, written as STEP with whole round faces, so that the plugin's
//! reader makes the mesh of it (CamCraftLabs#1230).
//! Provenance: our own test geometry; the entities are those of ISO 10303-42.

#![allow(dead_code)] // each test file compiles the module for itself
#[path = "../../../machinability-web/tests/stepgen/mod.rs"]
mod stepgen;

use stepgen::{Step, X, Z};

/// A piece of the outline: from its point to the next one, straight, or round about the centre given: a
/// hollow quarter round, or a quarter or a half round that stands out of the part.
#[derive(Clone, Copy)]
pub enum To {
    Line([f64; 2]),
    Hollow([f64; 2], [f64; 2]),
    Round([f64; 2], [f64; 2]),
}

impl To {
    fn from(&self) -> [f64; 2] {
        match *self {
            To::Line(p) | To::Hollow(p, _) | To::Round(p, _) => p,
        }
    }
}

/// The STEP of the counter-clockwise outline of (radius, z) points turned about z.
pub fn turned_step(outline: &[To]) -> String {
    let mut s = Step::new();
    let n = outline.len();
    let at = |p: [f64; 2]| [p[0], 0.0, p[1]];
    let ends: Vec<_> = (outline.iter()).map(|o| s.vertex(at(o.from()))).collect();
    let rings: Vec<_> = (0..n)
        .map(|k| {
            let [r, z] = outline[k].from();
            s.arc(ends[k], ends[k], [0.0, 0.0, z], Z, X, r)
        })
        .collect();
    let mut faces = Vec::new();
    for (k, piece) in outline.iter().enumerate() {
        let next = (k + 1) % n;
        let (p, q) = (piece.from(), outline[next].from());
        let (dr, dz) = (q[0] - p[0], q[1] - p[1]);
        if let To::Hollow(_, c) | To::Round(_, c) = *piece {
            // Hollow, from the wall down to the floor: the part is outside the tube.
            let round = matches!(piece, To::Round(..));
            let far = (p[0] - c[0]).hypot(p[1] - c[1]);
            let about = if round { -1.0 } else { 1.0 };
            let seam = s.arc(ends[k], ends[next], at(c), [0.0, about, 0.0], X, far);
            let torus = s.torus([0.0, 0.0, c[1]], Z, X, c[0], far);
            let lp = [
                (rings[next], false),
                (seam, false),
                (rings[k], true),
                (seam, true),
            ];
            faces.push(s.face(torus, round, &lp));
        } else if dz.abs() < 1e-9 {
            // A flat ring: it looks down where the outline runs outwards.
            let up = dr < 0.0;
            let way = if up { Z } else { [0.0, 0.0, -1.0] };
            let plane = s.plane([0.0, 0.0, p[1]], way, X);
            let (outer, inner) = if up { (k, next) } else { (next, k) };
            let loops: [&[(usize, bool)]; 2] = [&[(rings[outer], up)], &[(rings[inner], !up)]];
            faces.push(s.face_with_holes(plane, true, &loops));
        } else {
            // Round: it looks away from the axis where the outline runs up.
            let seam = s.line(ends[k], ends[next]);
            let (o, r) = ([0.0, 0.0, p[1]], p[0]);
            let round = if dr.abs() < 1e-9 {
                s.cylinder(o, Z, X, r)
            } else {
                // A cone widens along its axis.
                let way = if dr * dz > 0.0 { Z } else { [0.0, 0.0, -1.0] };
                s.cone(o, way, X, r, (dr / dz).abs().atan())
            };
            let lp = [
                (rings[k], true),
                (seam, true),
                (rings[next], false),
                (seam, false),
            ];
            faces.push(s.face(round, dz > 0.0, &lp));
        }
    }
    s.text(&faces)
}

/// The straight pieces of an outline.
pub fn lines(points: &[[f64; 2]]) -> Vec<To> {
    points.iter().map(|&p| To::Line(p)).collect()
}
