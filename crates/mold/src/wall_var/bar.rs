//! MOLD-WALL-VAR (CamCraftLabs#1099): tells the width of a bar from its wall. A bar a little wider
//! than it is thick has two pairs of skins that face each other; the closer pair is the wall, and
//! the other pair measures how wide the bar is.
//! Provenance: our own geometry; the count of directions is our own choice.

use super::{PARALLEL, Part, SAME_LENGTH};
use crate::sample::WALL_OPPOSITE;
use machinability::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};

/// The first look round the middle of a measure is along this many lines square to it, evenly
/// spaced. Each skin they meet then gives the line square to itself, so the width of a flat bar
/// is exact however the part is turned.
const LINES: usize = 4;

/// True when the measure at sample `i` (thickness `t`) is the width of a bar: through the middle of
/// the measure, square to it, the part is thinner than `t` between two skins that face each other
/// as the two skins of any wall measure do, which a taper may join. Two sides that meet at a corner do not face each other, so the corner of a
/// plate is no bar.
pub(super) fn is_width(p: &Part, i: usize, t: f64) -> bool {
    let Some(s) = p.field.samples.get(i) else {
        return false;
    };
    let middle = sub(s.p, scale(s.n, t / 2.0));
    let axis = if s.n[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let e1 = unit(cross(s.n, axis));
    let e2 = cross(s.n, e1);
    let thinner = |d: V| {
        let (a, b) = (
            skin(p.mesh, middle, d),
            skin(p.mesh, middle, scale(d, -1.0)),
        );
        matches!((a, b), (Some((a, na)), Some((b, nb)))
            if a + b < t - SAME_LENGTH && dot(na, d) >= -PARALLEL && dot(na, nb) <= WALL_OPPOSITE)
    };
    (0..LINES).any(|k| {
        let a = k as f64 * std::f64::consts::PI / LINES as f64;
        let d = add(scale(e1, a.cos()), scale(e2, a.sin()));
        [d, scale(d, -1.0)].into_iter().any(|d| {
            // Only a skin nearer than `t` can be a side of a thinner wall.
            let Some((_, n)) = skin(p.mesh, middle, d).filter(|h| h.0 < t) else {
                return false;
            };
            let flat = sub(n, scale(s.n, dot(n, s.n)));
            len(flat) > 1e-6 && thinner(unit(flat))
        })
    })
}

/// The first skin that a line from `from` along `d` meets: how far, and its outward normal.
fn skin(mesh: &Mesh, from: V, d: V) -> Option<(f64, V)> {
    let (far, k) = mesh.hit(from, d)?;
    mesh.tris.get(k).map(|t| (far, t.n))
}
