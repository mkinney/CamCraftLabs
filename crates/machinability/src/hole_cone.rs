//! Surfaces of revolution from the mesh of a face: the outline (depth, radius) of a wall about an
//! axis, and the axis of a cone, which the readers do not give (MACH-HOLE-EDGE, CamCraftLabs#1618).
//! Provenance: our own geometry (the corners of the mesh lie on the exact surface; the middle of a
//! circle through three points).

use crate::brep::{Brep, Face};
use crate::geom::{V, add, cross, dot, len, scale, sub, unit};
use crate::hole_stack::Next;

/// Points of one ring of the mesh: the same depth and the same radius within these (mm).
const LEVEL: f64 = 1e-4;
const ROUND: f64 = 2e-3;
/// The middle of a straight line of the mesh is this share of the radius inside the circle at most
/// (a step of 20 degrees; the readers take 17).
const CHORD: f64 = 0.016;

/// The least and the greatest of some numbers.
pub(crate) fn span(all: impl Iterator<Item = f64>) -> [f64; 2] {
    all.fold([f64::MAX, f64::MIN], |s, x| [s[0].min(x), s[1].max(x)])
}

/// `r` is a radius of the mesh where the surface has `exact`: the same, or a bit less, because some
/// points of a mesh lie on the straight line between two points of the surface.
fn fits(r: f64, exact: f64) -> bool {
    r <= exact + ROUND && r >= exact - (CHORD * exact).clamp(ROUND, 0.15)
}

/// The outline (depth, radius) of a face that is turned about an axis, sorted by depth; `None`
/// when two of its points are at one depth and not at one radius.
pub(crate) fn outline(origin: V, axis: V, f: &Face) -> Option<Vec<[f64; 2]>> {
    let mut all: Vec<[f64; 2]> = f
        .vertices
        .iter()
        .map(|p| {
            let d = sub(*p, origin);
            let t = dot(d, axis);
            [t, len(sub(d, scale(axis, t)))]
        })
        .collect();
    all.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut levels: Vec<[f64; 2]> = Vec::new();
    for ring in all.chunk_by(|a, b| b[0] - a[0] < LEVEL) {
        let [low, r] = span(ring.iter().map(|p| p[1]));
        if !fits(low, r) {
            return None;
        }
        levels.push([ring[0][0], r]);
    }
    (levels.len() > 1).then_some(levels)
}

/// A cone from its mesh: a point of the axis, the axis, the radius there and its change along the
/// axis. The readers give no axis; it is that of a face beside it, when all its points fit.
pub(crate) fn cone(brep: &Brep, next: &Next, f: &Face) -> Option<(V, V, f64, f64)> {
    let axes = next
        .of(f.id)
        .filter_map(|n| brep.faces.get(n))
        .filter_map(|n| {
            let normal = (n.kind == "plane").then_some(n.normal);
            normal.or(n.axis).map(unit)
        });
    for axis in axes {
        let depth = |p: &V| dot(*p, axis);
        let top = f.vertices.iter().map(depth).fold(f64::MIN, f64::max);
        let low = f.vertices.iter().map(depth).fold(f64::MAX, f64::min);
        for level in [top, low] {
            let ring: Vec<V> = f
                .vertices
                .iter()
                .filter(|p| (depth(p) - level).abs() < LEVEL)
                .copied()
                .collect();
            let Some(o) = middle(&ring) else { continue };
            let Some(line) = outline(o, axis, f) else {
                continue;
            };
            let (Some(a), Some(b)) = (line.first(), line.last()) else {
                continue;
            };
            let slope = (b[1] - a[1]) / (b[0] - a[0]);
            let at = |t: f64| a[1] + (t - a[0]) * slope;
            if line.iter().all(|p| fits(p[1], at(p[0]))) {
                return Some((o, axis, at(0.0), slope));
            }
        }
    }
    None
}

/// The middle of the circle through a point of a ring, the one farthest from it, and the one
/// farthest from the line between these two. A farthest point is never one inside the circle.
fn middle(ring: &[V]) -> Option<V> {
    let first = *ring.first()?;
    let far = |from: &dyn Fn(V) -> f64| {
        ring.iter()
            .copied()
            .max_by(|p, q| from(*p).total_cmp(&from(*q)))
    };
    let a = far(&|p| len(sub(p, first)))?;
    let b = sub(far(&|p| len(sub(p, a)))?, a);
    let c = sub(far(&|p| len(cross(sub(p, a), b)))?, a);
    let n = cross(b, c);
    let size = dot(n, n);
    if size < 1e-9 * dot(b, b).max(1e-9) {
        return None;
    }
    let to = add(scale(cross(n, b), dot(c, c)), scale(cross(c, n), dot(b, b)));
    Some(add(a, scale(to, 0.5 / size)))
}
