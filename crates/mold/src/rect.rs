//! The smallest rectangle round a flat face, for the land of a living hinge (MOLD-HINGE,
//! CamCraftLabs#626). Provenance: our own code on two textbook results: the convex hull by the
//! monotone chain, and that a minimum-area enclosing rectangle has a side along a hull edge
//! (Freeman and Shapira, Communications of the ACM 18(7), 1975). Every hull edge is tried, so the
//! size does not depend on how the part is turned.

use machinability::brep::Face;
use machinability::geom::{V, add, cross, dot, scale, unit};

/// Hull points closer than this are one point, in mm: the direction of a shorter edge is noise.
const SAME: f64 = 1e-6;

/// A unit basis (u, v) of the plane with normal `n`.
pub(crate) fn basis(n: V) -> (V, V) {
    let helper = if n[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = unit(cross(n, helper));
    (u, cross(n, u))
}

/// The least and the greatest height of the face's points along `d`.
pub(crate) fn span(f: &Face, d: V) -> (f64, f64) {
    f.vertices.iter().fold((f64::MAX, f64::MIN), |(lo, hi), v| {
        (lo.min(dot(*v, d)), hi.max(dot(*v, d)))
    })
}

/// Twice the signed area of the triangle a, b, c: above 0 for a left turn.
fn turn(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// One half of the hull of sorted points, without its last point.
fn chain(points: impl Iterator<Item = [f64; 2]>) -> Vec<[f64; 2]> {
    let mut half: Vec<[f64; 2]> = Vec::new();
    for p in points {
        while let [.., a, b] = half.as_slice()
            && turn(*a, *b, p) <= 0.0
        {
            half.pop();
        }
        half.push(p);
    }
    half.pop();
    half
}

/// The convex hull of `points`, in order round it, without its first point again.
fn hull(mut points: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    points.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let mut out = chain(points.iter().copied());
    out.extend(chain(points.iter().rev().copied()));
    out
}

/// The smallest rectangle round a flat face: its length, its width and the direction of the
/// length. A face with no area gives a width of 0.
pub(crate) fn rectangle(f: &Face) -> (f64, f64, V) {
    let (u, v) = basis(unit(f.normal));
    let flat = f.vertices.iter().map(|p| [dot(*p, u), dot(*p, v)]);
    let ring = hull(flat.collect());
    let mut best = (f64::MAX, 0.0, 0.0, u);
    for (p, q) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        let (x, y) = (q[0] - p[0], q[1] - p[1]);
        let size = x.hypot(y);
        if size < SAME {
            continue;
        }
        let (c, s) = (x / size, y / size);
        let a = add(scale(u, c), scale(v, s));
        let b = add(scale(u, -s), scale(v, c));
        let (a0, a1) = span(f, a);
        let (b0, b1) = span(f, b);
        let (ea, eb) = (a1 - a0, b1 - b0);
        if ea * eb < best.0 {
            best = if ea >= eb {
                (ea * eb, ea, eb, a)
            } else {
                (ea * eb, eb, ea, b)
            };
        }
    }
    (best.1, best.2, best.3)
}
