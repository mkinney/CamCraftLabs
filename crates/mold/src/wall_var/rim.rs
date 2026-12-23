//! MOLD-WALL-VAR (CamCraftLabs#1068): the nominal wall of the rule, and the rims and ledges whose
//! height along the pull is not a wall of the part.
//! Provenance: our own geometry; the shares are our own choices.

use super::solid::Pairs;
use super::{PARALLEL, Part};
use crate::sample::Field;
use machinability::geom::{Mesh, V, add, cross, dot, scale, sub, unit};

/// A face runs across the pull when its normal is within about 18 degrees of the pull axis (our
/// own choice): its wall measures run along the pull, and a narrow one of them is a rim or a ledge.
const ACROSS: f64 = 0.95;
/// The width of a face is the least of its chords through the point, over this many directions in
/// the face (our own choice: 15 degrees apart, so a chord is at most 0.9 % off the true width).
const WIDTH_DIRECTIONS: usize = 12;

/// The nominal wall of this rule: the median of the wall measures whose two skins face each other
/// nearly parallel across the pull (CamCraftLabs#1068). The measures of a taper transition are left
/// out: a ray from a taper meets the face across at an angle and carries every thickness of the
/// taper, which pulls the median of the whole field off the wall the part is built of (the narrow
/// 1.05 mm edge of CamCraftLabs#1068 measured 0.74 mm at 1 mm samples). None when no sample faces
/// its ray back nearly parallel; then the caller's nominal stands.
pub(super) fn nominal(field: &Field) -> Option<f64> {
    let mut w: Vec<f64> = (0..field.samples.len())
        .filter(|&i| field.facing[i] <= PARALLEL)
        .filter_map(|i| field.wall(i))
        .collect();
    if w.is_empty() {
        return None;
    }
    w.sort_by(f64::total_cmp);
    Some(w[w.len() / 2])
}

/// True when the measure at sample `i` (thickness `t`) is the height of a rim or a ledge, not a
/// wall of the part (CamCraftLabs#1068): the ray runs along the pull, the two skins of the measure
/// are narrower than the nominal wall, and either the measure is thinner than the nominal wall or
/// no taper leads the region up from the wall it belongs to. A rim at least as wide as the nominal
/// wall is a wall of its own -- a shelf the part stands on -- and is not a ledge.
pub(super) fn is_ledge(p: &Part, i: usize, t: f64, nominal: f64, pairs: &Pairs) -> bool {
    let f = p.field;
    let s = &f.samples[i];
    if dot(s.n, p.settings.pull).abs() < ACROSS {
        return false;
    }
    let Some((_, g)) = f.ray[i] else {
        return false;
    };
    let across = sub(s.p, scale(s.n, t));
    let width = face_width(p.mesh, s.face, s.p, s.n).min(face_width(p.mesh, g, across, f.back[i]));
    if width >= nominal {
        return false;
    }
    t < nominal || !super::solid::behind_a_taper(p, i, t, pairs)
}

/// The least width of face `f` through the point `p` (outward normal `n`): the shortest chord of
/// the face over `WIDTH_DIRECTIONS` directions in the face at `p` (our own choice). A direction
/// whose line leaves the face at once (a curved face met across the grain) does not narrow it.
fn face_width(mesh: &Mesh, f: usize, p: V, n: V) -> f64 {
    let e1 = if n[0].abs() < 0.9 {
        unit(cross(n, [1.0, 0.0, 0.0]))
    } else {
        unit(cross(n, [0.0, 1.0, 0.0]))
    };
    let e2 = cross(n, e1);
    let mut least = f64::MAX;
    for k in 0..WIDTH_DIRECTIONS {
        let a = (k as f64) * std::f64::consts::PI / WIDTH_DIRECTIONS as f64;
        let d = add(scale(e1, a.cos()), scale(e2, a.sin()));
        least = least.min(chord(mesh, f, p, d));
    }
    least
}

/// The length of the part of the line through `p` along `d` that lies inside face `f`: the piece
/// of the line the face covers at `p`, or all of it when the line leaves the face's plane at once
/// and the face is met across the grain. The point may lie a little off the plane (the ray's hit
/// point): each triangle is met in the plane through `p` parallel to it. A face with a hole -- a
/// rim ring -- has its far side in another piece of the line, and the hole keeps the two apart:
/// the width of the ring at `p` is the piece at `p`, not the whole line (CamCraftLabs#1068).
fn chord(mesh: &Mesh, f: usize, p: V, d: V) -> f64 {
    let tol = 1e-6;
    // The pieces of the line inside the face: one interval per triangle the line meets.
    let mut pieces: Vec<(f64, f64)> = Vec::new();
    for t in mesh.tris.iter().filter(|t| t.face == f) {
        if dot(d, t.n).abs() > 1e-9 {
            continue;
        }
        let mut a = f64::NEG_INFINITY;
        let mut b = f64::INFINITY;
        let mut out = false;
        // Clip the line against the three edges: inside the triangle on the left of each edge.
        for (u, v) in [(t.a, t.b), (t.b, t.c), (t.c, t.a)] {
            let ln = cross(t.n, sub(v, u));
            let c = dot(sub(u, p), ln);
            let m = dot(d, ln);
            if m > 1e-9 {
                a = a.max(c / m);
            } else if m < -1e-9 {
                b = b.min(c / m);
            } else if c > tol {
                // Parallel to this edge and on its outside: the line misses the triangle.
                out = true;
                break;
            }
        }
        if !out && a <= b {
            pieces.push((a, b));
        }
    }
    if pieces.is_empty() {
        return f64::MAX;
    }
    // The piece at `p`: grow from it through the pieces it joins, the triangles tiling the face.
    let (mut lo, mut hi) = (0.0, 0.0);
    let mut more = true;
    while more {
        more = false;
        for &(a, b) in &pieces {
            if a <= hi + tol && b >= lo - tol && (a < lo || b > hi) {
                lo = lo.min(a);
                hi = hi.max(b);
                more = true;
            }
        }
    }
    (hi - lo).max(0.0)
}
