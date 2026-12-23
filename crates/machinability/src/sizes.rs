//! The sizes of the part that do not depend on how it is turned in the file (CamCraftLabs#1084): its
//! extent along a direction, its smallest width square to one, and its thickness.
//! Provenance: our own geometry; the smallest width of a convex outline lies square to one of its
//! edges (a known property, used in rotating calipers).

use crate::brep::{Brep, Face};
use crate::geom::{V, cross, dot, unit};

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

/// The part's smallest width in the plane of `u` and `v`.
pub fn narrowest(brep: &Brep, u: V, v: V) -> f64 {
    width(brep.faces.iter().flat_map(|f| f.vertices.iter()), u, v)
}

/// The smallest width of the points in the plane of `u` and `v`: the smallest distance between two
/// parallel lines with all of them between. One of the lines lies on an edge of the convex
/// outline, so each edge is tried.
pub fn width<'a>(of: impl Iterator<Item = &'a V>, u: V, v: V) -> f64 {
    let hull = hull(of, u, v);
    let width = hull
        .windows(2)
        .filter_map(|e| {
            let long = (e[1][0] - e[0][0]).hypot(e[1][1] - e[0][1]);
            let far = hull
                .iter()
                .map(|q| turn(e[0], e[1], *q))
                .fold(0.0, f64::max);
            (long > TOL).then_some(far / long)
        })
        .fold(f64::MAX, f64::min);
    if width == f64::MAX { 0.0 } else { width }
}

/// The whole part lies over the face `id`, seen square to `u` and `v`: each of its points is
/// inside the convex outline of the face.
pub fn covers(brep: &Brep, id: usize, u: V, v: V) -> bool {
    let Some(face) = brep.faces.iter().find(|f| f.id == id) else {
        return false;
    };
    let hull = hull(face.vertices.iter(), u, v);
    let all = brep.faces.iter().flat_map(|f| f.vertices.iter());
    let points: Vec<[f64; 2]> = all.map(|q| [dot(*q, u), dot(*q, v)]).collect();
    let mut edges = hull.windows(2).filter_map(|e| {
        let long = (e[1][0] - e[0][0]).hypot(e[1][1] - e[0][1]);
        (long > TOL).then_some((e[0], e[1], long))
    });
    hull.len() > 3 && edges.all(|(a, b, long)| points.iter().all(|q| turn(a, b, *q) / long >= -TOL))
}

/// The whole part, seen square to `u` and `v`, lies in a box round the face that is drawn along one
/// of the edges of the face's convex outline. For a rectangular face this is the face itself.
pub fn boxed(brep: &Brep, face: &Face, u: V, v: V) -> bool {
    let own = hull(face.vertices.iter(), u, v);
    let part = hull(brep.faces.iter().flat_map(|f| f.vertices.iter()), u, v);
    let range = |of: &[[f64; 2]], a: [f64; 2]| {
        of.iter()
            .map(|q| q[0] * a[0] + q[1] * a[1])
            .fold((f64::MAX, f64::MIN), |(lo, hi), t| (lo.min(t), hi.max(t)))
    };
    own.windows(2).any(|e| {
        let (x, y) = (e[1][0] - e[0][0], e[1][1] - e[0][1]);
        let long = x.hypot(y);
        let along = [x / long, y / long];
        long > TOL
            && [along, [-along[1], along[0]]].iter().all(|a| {
                let (face, all) = (range(&own, *a), range(&part, *a));
                all.0 >= face.0 - TOL && all.1 <= face.1 + TOL
            })
    })
}

/// Twice the area of the triangle `a`, `b`, `c`; positive when `c` lies left of `a` to `b`.
fn turn(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// The convex outline of the points in the plane of `u` and `v`, counterclockwise and closed.
fn hull<'a>(of: impl Iterator<Item = &'a V>, u: V, v: V) -> Vec<[f64; 2]> {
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
