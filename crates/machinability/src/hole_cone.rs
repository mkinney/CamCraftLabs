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

/// A ring of up to this many points is tried in every way.
const FEW: usize = 16;
/// The parts of a round outline.
const FINE: usize = 24;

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

/// More points on a round outline (a ball, a round), the points of the mesh are up to 17 degrees
/// apart: the arc through its ends with the radius of the file, or else the one through its ends and
/// its middle. All its points are on it, or on a straight line between two that are.
pub(crate) fn finer(f: &Face, line: &[[f64; 2]]) -> Option<Vec<[f64; 2]>> {
    let (a, b, c) = (*line.first()?, *line.get(line.len() / 2)?, *line.last()?);
    let flat = |p: [f64; 2]| [p[0], p[1], 0.0];
    let around = |o: V, sag: f64| {
        let r = len(sub(flat(a), o));
        let on = |p: &[f64; 2]| {
            let by = len(sub(flat(*p), o)) - r;
            by < ROUND && by > -(sag * r).max(ROUND)
        };
        line.iter().all(on).then_some((o, r))
    };
    let known = centre(f, a, c).and_then(|o| around(flat(o), CHORD));
    let by_three = || around(middle(&[a, b, c].map(flat))?, 0.0);
    let (o, r) = known.or_else(by_three)?;
    let angle = |p: [f64; 2]| (p[1] - o[1]).atan2(p[0] - o[0]);
    let near =
        |x: f64, to: f64| x - std::f64::consts::TAU * ((x - to) / std::f64::consts::TAU).round();
    let from = angle(a);
    let half = if line.len() == 2 {
        from
    } else {
        near(angle(b), from)
    };
    let to = near(angle(c), half);
    let point = |i: usize| {
        let w = from + (to - from) * i as f64 / FINE as f64;
        [o[0] + r * w.cos(), o[1] + r * w.sin()]
    };
    Some((1..FINE).fold(vec![a], |mut all, i| {
        all.push(point(i));
        all
    }))
    .map(|mut all| {
        all.push(c);
        all
    })
    .filter(|all| all.windows(2).all(|w| w[1][0] > w[0][0]))
}

/// The middle of the arc between two points of an outline: that of a ball is on the axis, that of an
/// inside round is on the side of the axis, and that of an outside round on the other side.
fn centre(f: &Face, a: [f64; 2], b: [f64; 2]) -> Option<[f64; 2]> {
    let (t, r) = (b[0] - a[0], b[1] - a[1]);
    let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    if f.kind == "sphere" {
        return Some([mid[0] + mid[1] * r / t, 0.0]);
    }
    let (tube, inside) = (f.radius?, f.concave?);
    let half = t.hypot(r) / 2.0;
    let far = (tube * tube - half * half).max(0.0).sqrt();
    let by = if inside { -far } else { far } / (2.0 * half);
    (tube > half - ROUND).then(|| [mid[0] - by * r, mid[1] + by * t])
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
            let Some(o) = middle_of(&ring) else { continue };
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

/// The middle of the circle that a ring of mesh points lies on. Part of a ring can start and end with
/// points that lie on the straight line between two points of the circle: then it is the circle
/// through three of its points that has none of the others outside.
fn middle_of(ring: &[V]) -> Option<V> {
    let holds = |o: &V, on: V| {
        let r = len(sub(on, *o));
        ring.iter().all(|p| len(sub(*p, *o)) < r + LEVEL)
    };
    let n = ring.len();
    let first = middle(ring)?;
    let far = ring.iter().map(|p| len(sub(*p, first)));
    let [low, high] = span(far);
    if high - low < LEVEL || !(4..=FEW).contains(&n) {
        return Some(first);
    }
    let triples = (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j)));
    let triples = triples.flat_map(|(i, j)| (j + 1..n).map(move |k| [i, j, k]));
    let on = |o: &V, r: f64| {
        let same = |p: &&V| (len(sub(**p, *o)) - r).abs() < LEVEL;
        ring.iter().filter(same).count()
    };
    let found = triples.filter_map(|t| {
        let p = t.map(|i| ring[i]);
        let o = middle(&p)?;
        holds(&o, p[0]).then(|| (on(&o, len(sub(p[0], o))), o))
    });
    found.max_by_key(|x| x.0).map(|x| x.1).or(Some(first))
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
