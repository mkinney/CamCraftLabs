//! A part drawn along y from one closed outline and turned in space, written as STEP, so that the
//! plugin's reader makes the mesh of it (CamCraftLabs#1365).
//! Provenance: our own test geometry; the entities are those of ISO 10303-42.

#![allow(dead_code)] // each test file compiles the module for itself
#[path = "../../../machinability-web/tests/stepgen/mod.rs"]
mod stepgen;

use stepgen::{P, Step, X, Y};

/// The point or way `p` turned by `degrees` about the unit axis `axis` through the origin.
pub fn turn(p: P, axis: P, degrees: f64) -> P {
    let (s, c) = degrees.to_radians().sin_cos();
    let along = (0..3).map(|k| axis[k] * p[k]).sum::<f64>();
    let cross = |k: usize| {
        let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        axis[i] * p[j] - axis[j] * p[i]
    };
    [0, 1, 2].map(|k| p[k] * c + cross(k) * s + axis[k] * along * (1.0 - c))
}

/// The STEP of the counter-clockwise outline of (x, z) points drawn from y 0 to `long`, each point
/// and way of it put through `turned`.
pub fn prism_step(outline: &[[f64; 2]], long: f64, turned: impl Fn(P) -> P) -> String {
    let mut s = Step::new();
    let n = outline.len();
    let at = |p: [f64; 2], y: f64| turned([p[0], y, p[1]]);
    let [near, far] = [0.0, long].map(|y| -> Vec<_> {
        let points = outline.iter().map(|&p| at(p, y));
        points.map(|p| s.vertex(p)).collect()
    });
    let mut round =
        |v: &[(usize, P)]| -> Vec<usize> { (0..n).map(|k| s.line(v[k], v[(k + 1) % n])).collect() };
    let (low, high) = (round(&near), round(&far));
    let along: Vec<usize> = (0..n).map(|k| s.line(near[k], far[k])).collect();
    let mut faces = Vec::new();
    for k in 0..n {
        let next = (k + 1) % n;
        let (p, q) = (outline[k], outline[next]);
        let (dx, dz) = (q[0] - p[0], q[1] - p[1]);
        let l = dx.hypot(dz);
        let out = turned([dz / l, 0.0, -dx / l]);
        let plane = s.plane(at(p, 0.0), out, turned(Y));
        let lp = [
            (along[k], true),
            (high[k], true),
            (along[next], false),
            (low[k], false),
        ];
        faces.push(s.face(plane, true, &lp));
    }
    let front = s.plane(at(outline[0], 0.0), turned([0.0, -1.0, 0.0]), turned(X));
    let lp: Vec<_> = low.iter().map(|&e| (e, true)).collect();
    faces.push(s.face(front, true, &lp));
    let back = s.plane(at(outline[0], long), turned(Y), turned(X));
    let lp: Vec<_> = high.iter().rev().map(|&e| (e, false)).collect();
    faces.push(s.face(back, true, &lp));
    s.text(&faces)
}
