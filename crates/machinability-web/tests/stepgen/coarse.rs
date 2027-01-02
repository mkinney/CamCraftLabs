//! A plate whose hole has a mesh that is too coarse to judge (CamCraftLabs#1617). Our own STEP reader
//! makes no such mesh, so this one is made coarser after the reading.
//! Provenance: our own code.
#![allow(dead_code)] // each test file compiles this module for itself

use super::plate::{Bar, plate};
use machinability::brep::Brep;

/// A plate 24 x 24 x 10 with a D5 hole in its middle, as STEP text.
pub fn text(bars: &[Bar]) -> String {
    plate([24.0, 24.0, 10.0], &[(12.0, 12.0, 2.5)], bars)
}

/// The part `b`, read from [`text`], with corners of the mesh of its hole at the angles `at`
/// (degrees) only.
pub fn coarse(mut b: Brep, at: &[f64]) -> Brep {
    for f in &mut b.faces {
        for v in &mut f.vertices {
            let (x, y) = (v[0] - 12.0, v[1] - 12.0);
            if (x.hypot(y) - 2.5).abs() > 1e-6 {
                continue;
            }
            let turn = y.atan2(x).to_degrees().rem_euclid(360.0);
            let near = at.iter().rev().find(|a| **a <= turn + 1e-6);
            let (sin, cos) = near.expect("a corner at 0").to_radians().sin_cos();
            (v[0], v[1]) = (12.0 + 2.5 * cos, 12.0 + 2.5 * sin);
        }
        let v = f.vertices.clone();
        f.triangles
            .retain(|t| v[t[0]] != v[t[1]] && v[t[1]] != v[t[2]] && v[t[2]] != v[t[0]]);
    }
    b
}
