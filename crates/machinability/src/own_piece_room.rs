//! The room for a joint when a piece is made apart (`own_piece`, CamCraftLabs#1293): solid material
//! for a screw in the foot of a tall block, and material round and under the hole for a pin.
//! Provenance: our own geometry (triangles cut to a layer and seen along the piece).

use crate::geom::{Mesh, Tri, V, add, cross, dot, len, scale, sub};
use crate::sizes::square_to;
use std::f64::consts::PI;

type P = [f64; 2];

/// Distances within this (mm) count as the same (as in own_piece.rs).
const TOL: f64 = 1e-3;
/// The place for the screw is searched this fine (mm).
const FINE: f64 = 0.02;

/// A screw goes into the foot of the piece `tris`, which stands along `d` on the plane at `z`: a
/// round bar `wide` across fits into its solid material there, `wide` high. So a thin wall has no
/// room however long it is, and a hollow counts as air.
pub fn screw(tris: &[Tri], d: V, z: f64, wide: f64) -> bool {
    let layer = layer(tris, d, (z, z + wide));
    let points = || layer.iter().flatten();
    let ends = |k: usize| {
        let on = points().map(|p| p[k]);
        on.fold((f64::MAX, f64::MIN), |(a, b), t| (a.min(t), b.max(t)))
    };
    if layer.is_empty() {
        return false;
    }
    let ((x0, x1), (y0, y1)) = (ends(0), ends(1));
    let need = wide / 2.0 - FINE;
    // Squares (middle, half a side). No point of a square is further from the faces than its middle
    // is, plus the way to its corner.
    let half = (x1 - x0).max(y1 - y0) / 2.0;
    let mut open = vec![([(x0 + x1) / 2.0, (y0 + y1) / 2.0], half)];
    while let Some((p, half)) = open.pop() {
        let gap = nearest(&layer, p);
        let gap = if solid(tris, d, z, p) { gap } else { -gap };
        if gap >= need {
            return true;
        }
        let corner = half * std::f64::consts::SQRT_2;
        if corner > FINE && gap + corner >= need {
            let h = half / 2.0;
            for (x, y) in [(-h, -h), (h, -h), (-h, h), (h, h)] {
                open.push(([p[0] + x, p[1] + y], h));
            }
        }
    }
    false
}

/// A hole of radius `r` along `d`, drilled at `foot` in the face there, keeps `wall` of material on
/// each side and under the face. The sides are looked at one diameter deep, or as deep as the
/// material is: how deep the pin must sit is not known here.
pub fn pin(mesh: &Mesh, d: V, foot: V, r: f64, wall: f64) -> bool {
    let down = scale(d, -1.0);
    let Some((under, _)) = mesh.hit(add(foot, scale(down, TOL)), down) else {
        return false;
    };
    let (under, z) = (under + TOL, dot(foot, d));
    let (u, v) = square_to(d);
    let sides = layer(&mesh.tris, d, (z - under.min(2.0 * r), z));
    under >= wall - TOL && nearest(&sides, [dot(foot, u), dot(foot, v)]) - r >= wall - TOL
}

/// What of the triangles lies between two heights along `d`, seen along `d`.
fn layer(tris: &[Tri], d: V, (lo, hi): (f64, f64)) -> Vec<Vec<P>> {
    let (u, v) = square_to(d);
    let cut = |t: &Tri| {
        let z = [t.a, t.b, t.c].map(|q| dot(q, d));
        let (low, high) = (z[0].min(z[1]).min(z[2]), z[0].max(z[1]).max(z[2]));
        if high <= lo + TOL || low >= hi - TOL {
            return None;
        }
        let part = above(&[t.a, t.b, t.c], d, lo);
        let part = above(&part, scale(d, -1.0), -hi);
        let flat: Vec<P> = part.iter().map(|q| [dot(*q, u), dot(*q, v)]).collect();
        (!flat.is_empty()).then_some(flat)
    };
    tris.iter().filter_map(cut).collect()
}

/// The part of a convex polygon that lies at `z` or higher along `d`.
fn above(polygon: &[V], d: V, z: f64) -> Vec<V> {
    let mut out = Vec::new();
    for (i, a) in polygon.iter().enumerate() {
        let b = polygon[(i + 1) % polygon.len()];
        let (ha, hb) = (dot(*a, d) - z, dot(b, d) - z);
        if ha >= 0.0 {
            out.push(*a);
        }
        if ha * hb < 0.0 {
            out.push(add(*a, scale(sub(b, *a), ha / (ha - hb))));
        }
    }
    out
}

/// The distance from `p` to the nearest of the polygons.
fn nearest(polygons: &[Vec<P>], p: P) -> f64 {
    let each = polygons.iter().map(|q| distance(q, p));
    each.fold(f64::MAX, f64::min)
}

/// The distance from `p` to a convex polygon, 0 inside it. An upright face is seen as a line.
fn distance(polygon: &[P], p: P) -> f64 {
    let (mut left, mut right, mut best) = (true, true, f64::MAX);
    for (i, a) in polygon.iter().enumerate() {
        let b = polygon[(i + 1) % polygon.len()];
        let (e, w) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
        let long = e[0] * e[0] + e[1] * e[1];
        let turn = e[0] * w[1] - e[1] * w[0];
        // An edge without length says nothing about the side.
        if long > 1e-18 {
            left &= turn > 1e-9;
            right &= turn < -1e-9;
        }
        let t = ((e[0] * w[0] + e[1] * w[1]) / long.max(1e-18)).clamp(0.0, 1.0);
        best = best.min((w[0] - t * e[0]).hypot(w[1] - t * e[1]));
    }
    if left || right { 0.0 } else { best }
}

/// The piece is solid at `p` on the plane at `z`: its faces, which are open only at that plane, then
/// cover the whole half of the view from there, and none of it from outside.
fn solid(tris: &[Tri], d: V, z: f64, p: P) -> bool {
    let (u, v) = square_to(d);
    let from = add(add(scale(u, p[0]), scale(v, p[1])), scale(d, z));
    let seen = |t: &Tri| {
        let [a, b, c] = [t.a, t.b, t.c].map(|q| sub(q, from));
        let (la, lb, lc) = (len(a), len(b), len(c));
        let near = la * lb * lc + dot(a, b) * lc + dot(b, c) * la + dot(c, a) * lb;
        2.0 * dot(a, cross(b, c)).atan2(near)
    };
    tris.iter().map(seen).sum::<f64>() > PI
}
