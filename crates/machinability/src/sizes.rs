//! The sizes of the part that do not depend on how it is turned in the file (CamCraftLabs#1084): its
//! extent along a direction, its smallest width square to one, and its thickness.
//! Provenance: our own geometry; the smallest width of a convex outline lies square to one of its
//! edges (a known property, used in rotating calipers).

use crate::brep::{Brep, Face};
use crate::geom::{V, add, cross, dot, scale, sub, unit};

/// Distances within this (mm) count as the same.
const TOL: f64 = 1e-3;
/// Directions within about 0.1 degree count as the same.
const SAME: f64 = 0.999_998;
/// The width square to a direction is searched for this many directions of the part's own faces,
/// the largest faces first.
const SEARCHED: usize = 12;

/// Two directions square to `d` and to each other.
pub fn square_to(d: V) -> (V, V) {
    let r = if d[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = unit(cross(d, r));
    (u, cross(d, u))
}

/// The thickness of the part: its smallest size along and square to the normals of its flat faces
/// and the axes of its round ones. These directions turn with the part, so the thickness does not
/// depend on how the part lies in the file. A part with no flat and no round face is measured
/// along `d` and square to it.
pub fn thickness(brep: &Brep, d: V) -> f64 {
    let mut own: Vec<(V, f64)> = Vec::new();
    for f in brep.faces.iter().filter(|f| !f.vertices.is_empty()) {
        let n = if f.kind == "plane" {
            unit(f.normal)
        } else if let Some(a) = f.axis {
            unit(a)
        } else {
            continue;
        };
        match own.iter_mut().find(|(o, _)| dot(*o, n).abs() > SAME) {
            Some((_, area)) => *area += f.area,
            None => own.push((n, f.area)),
        }
    }
    if own.is_empty() {
        own.push((d, 0.0));
    }
    own.sort_by(|a, b| b.1.total_cmp(&a.1));
    let along = own.iter().map(|(n, _)| extent(brep, *n));
    let across = own.iter().take(SEARCHED).map(|(n, _)| {
        let (u, v) = square_to(*n);
        narrowest(brep, u, v)
    });
    along.chain(across).fold(f64::MAX, f64::min)
}

/// The part's extent along a direction, over all its faces.
pub fn extent(brep: &Brep, d: V) -> f64 {
    let (lo, hi) = brep
        .faces
        .iter()
        .flat_map(|f| f.vertices.iter())
        .map(|v| dot(*v, d))
        .fold((f64::MAX, f64::MIN), |(lo, hi), t| (lo.min(t), hi.max(t)));
    if lo > hi { 0.0 } else { hi - lo }
}

/// How far the part reaches along the unit vector `a`: its extreme point, with a round side
/// measured as the arc. `None` for a part with no points at all.
pub fn reach(brep: &Brep, a: V) -> Option<f64> {
    let faces = brep.faces.iter();
    faces.filter_map(|f| face_reach(f, a)).reduce(f64::max)
}

/// The same for the one face `f`.
pub(crate) fn face_reach(f: &Face, a: V) -> Option<f64> {
    let points = f.vertices.iter().map(|q| dot(*q, a));
    points.chain(over_arc(f, a)).reduce(f64::max)
}

/// How far jaws that close along the unit vector `a` must open for the part: its extent, with a round
/// side measured as the arc. Between two chords of its mesh a D60 disc is 0.1 mm narrower.
pub fn opening(brep: &Brep, a: V) -> f64 {
    let both = reach(brep, a).zip(reach(brep, scale(a, -1.0)));
    both.map_or(0.0, |(one, other)| one + other)
}

/// How far the round face `f` reaches along `a`, square to its axis, when a triangle of its mesh lies
/// across that direction.
fn over_arc(f: &Face, a: V) -> Option<f64> {
    let (axis, o, radius) = (unit(f.axis?), f.origin?, f.radius?);
    if f.kind != "cylinder" || f.concave != Some(false) || dot(axis, a).abs() > TOL {
        return None;
    }
    // On which side of `a` a corner lies, seen along the axis; None behind the axis.
    let side = |i: &usize| {
        let w = sub(*f.vertices.get(*i)?, o);
        (dot(w, a) > 0.0).then(|| dot(cross(a, w), axis))
    };
    let mut triangles = f.triangles.iter();
    let across = triangles.any(|t| {
        let sides: Vec<f64> = t.iter().filter_map(side).collect();
        sides.len() == 3 && sides.iter().any(|s| *s >= 0.0) && sides.iter().any(|s| *s <= 0.0)
    });
    across.then(|| dot(o, a) + radius)
}

/// The part's smallest width in the plane of `u` and `v`, as the mesh has it.
fn narrowest(brep: &Brep, u: V, v: V) -> f64 {
    width(brep.faces.iter().flat_map(|f| f.vertices.iter()), u, v).0
}

/// The same, with a round side measured as the arc.
pub fn across(brep: &Brep, u: V, v: V) -> f64 {
    let points = brep.faces.iter().flat_map(|f| f.vertices.iter());
    let (_, [x, y]) = width(points, u, v);
    opening(brep, add(scale(u, x), scale(v, y)))
}

/// The smallest width of the points in the plane of `u` and `v`: the smallest distance between two
/// parallel lines with all of them between. One of the lines lies on an edge of the convex
/// outline, so each edge is tried. With it, the direction out of that edge.
pub(crate) fn width<'a>(of: impl Iterator<Item = &'a V>, u: V, v: V) -> (f64, [f64; 2]) {
    let hull = hull(of, u, v);
    let width = hull
        .windows(2)
        .filter_map(|e| {
            let long = (e[1][0] - e[0][0]).hypot(e[1][1] - e[0][1]);
            let far = hull
                .iter()
                .map(|q| turn(e[0], e[1], *q))
                .fold(0.0, f64::max);
            let out = [(e[1][1] - e[0][1]) / long, (e[0][0] - e[1][0]) / long];
            (long > TOL).then_some((far / long, out))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    width.unwrap_or((0.0, [0.0; 2]))
}

/// Twice the area of the triangle `a`, `b`, `c`; positive when `c` lies left of `a` to `b`.
pub(crate) fn turn(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// The convex outline of the points in the plane of `u` and `v`, counterclockwise and closed.
pub(crate) fn hull<'a>(of: impl Iterator<Item = &'a V>, u: V, v: V) -> Vec<[f64; 2]> {
    let mut points: Vec<[f64; 2]> = of.map(|q| [dot(*q, u), dot(*q, v)]).collect();
    points.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    // The lower half of the outline from left to right, then the upper half back.
    let mut hull: Vec<[f64; 2]> = Vec::new();
    for back in [false, true] {
        let start = hull.len();
        for i in 0..points.len() {
            let q = points[if back { points.len() - 1 - i } else { i }];
            while hull.len() >= start + 2
                && turn(hull[hull.len() - 2], hull[hull.len() - 1], q) <= 0.0
            {
                hull.pop();
            }
            hull.push(q);
        }
    }
    hull
}
