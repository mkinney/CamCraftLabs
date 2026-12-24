//! How the part lies in the file about the vertical axis of its setup, and the part laid straight
//! (CamCraftLabs#1212). A machinist lays a part square to the table by its flat sides, however it was
//! drawn. So the checks rate the part laid straight: the stock block, the sides that the tool comes
//! from and the angles of the faces turn with the part. Every place goes back to the file's axes.
//! Provenance: our own geometry (docs/decisions/1212-part-frame.md).

use crate::analysis::Analysis;
use crate::brep::{Brep, Face, edge_len};
use crate::geom::V;
use crate::rules::{Rules, p3};
use crate::sizes::hull;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

/// Distances within this (mm) count as the same.
const TOL: f64 = 1e-3;
/// A part that lies this straight (radians) is not turned: 0.001 mm over 100 mm.
const STRAIGHT: f64 = 1e-5;
/// Sides within this angle (radians) lie along the same direction.
const SAME: f64 = 1e-3;
/// A face counts as upright up to 30 degrees from it, as in `outline`.
const UPRIGHT: f64 = 0.866;
/// A flat on the outline is a side of the part when it is at least this much of the part's length
/// along it: not the small flat of a round part. Our own number.
const SIDE: f64 = 0.4;
/// Sizes within this share of the largest count as equal.
const EQUAL: f64 = 0.99;
/// The same for the boxes round an outline of chords: of a circle, up to about 20 degrees each.
const ROUND: f64 = 0.97;

type P = [f64; 2];

/// The turn that brings the part, laid straight, back to how it lies in the file. The default is
/// none.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Frame(Option<Turn>);

/// About the axis `axis` (0 to 2) of the file.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Turn {
    axis: usize,
    sin: f64,
    cos: f64,
}

/// One direction that the part could be laid along.
struct Way {
    angle: f64,
    /// The area of the sides on the outline, and of every upright flat face and lying round one;
    /// for straight edges, their length.
    outer: f64,
    all: f64,
}

/// The two axes square to `axis`, so that the three are right-handed.
fn others(axis: usize) -> [usize; 2] {
    [(axis + 1) % 3, (axis + 2) % 3]
}

fn along(q: P, a: P) -> f64 {
    q[0] * a[0] + q[1] * a[1]
}

/// The angle to the nearest of the two axes: from -45 (not included) up to 45 degrees.
fn quarter(angle: f64) -> f64 {
    let a = angle.rem_euclid(FRAC_PI_2);
    if a > FRAC_PI_4 + 1e-9 {
        a - FRAC_PI_2
    } else {
        a
    }
}

/// The extent of the points along the unit vector `a`.
fn extent(points: &[P], a: P) -> f64 {
    let (lo, hi) = points
        .iter()
        .map(|q| along(*q, a))
        .fold((f64::MAX, f64::MIN), |(lo, hi), t| (lo.min(t), hi.max(t)));
    (hi - lo).max(0.0)
}

/// The area of the box round the outline that lies at `angle`.
fn boxed(outline: &[P], angle: f64) -> f64 {
    let (sin, cos) = angle.sin_cos();
    extent(outline, [cos, sin]) * extent(outline, [-sin, cos])
}

/// The axis that the part turns about in the vise: the one that every tool direction runs along, or
/// Z, which is up in the model.
fn vertical(directions: &[V]) -> usize {
    let on = |k: usize| !directions.is_empty() && directions.iter().all(|d| d[k].abs() > 0.9999);
    (0..3).find(|k| on(*k)).unwrap_or(2)
}

/// Keeps the ways whose size is that of the largest, or `equal` of it.
fn largest(ways: &mut Vec<Way>, equal: f64, size: impl Fn(&Way) -> f64) {
    let most = ways.iter().map(&size).fold(f64::MIN, f64::max);
    ways.retain(|w| size(w) >= most - (1.0 - equal) * most.abs());
}

/// The ways to lay a part with no flat side and no lying hole: along its straight edges that lie, the
/// longest in all first (a flat face of two halves has one between them).
fn by_edges(brep: &Brep, [i, j]: [usize; 2]) -> Vec<Way> {
    let mut out = Vec::new();
    for e in brep.edges.iter().filter(|e| e.line) {
        let (x, y) = (e.b[i] - e.a[i], e.b[j] - e.a[j]);
        let long = x.hypot(y);
        if long > UPRIGHT * edge_len(e) && long > TOL {
            add(&mut out, quarter(y.atan2(x)), (0.0, long));
        }
    }
    out
}

/// The ways to lay a part without any of these: as it lies in the file, or along an edge of its
/// outline when the box round it is smaller there. The boxes round a round part are all the same.
fn by_outline(outline: &[P]) -> Vec<Way> {
    let edges = outline.windows(2).filter_map(|e| {
        let (x, y) = (e[1][0] - e[0][0], e[1][1] - e[0][1]);
        (x.hypot(y) > TOL).then(|| quarter(y.atan2(x)))
    });
    let mut out: Vec<Way> = std::iter::once(0.0)
        .chain(edges)
        .map(|angle| Way {
            angle,
            outer: 0.0,
            all: 0.0,
        })
        .collect();
    largest(&mut out, ROUND, |w| -boxed(outline, w.angle));
    out
}

/// Adds the sizes to the way at `angle`.
fn add(ways: &mut Vec<Way>, angle: f64, (outer, all): (f64, f64)) {
    let near = |w: &&mut Way| {
        let off = (w.angle - angle).abs();
        off.min(FRAC_PI_2 - off) < SAME
    };
    match ways.iter_mut().find(near) {
        Some(w) => {
            w.outer += outer;
            w.all += all;
        }
        None => ways.push(Way { angle, outer, all }),
    }
}

impl Frame {
    /// How the part lies: along the direction with the most side area on its outline; without such
    /// sides (a round part) along its other upright flat faces and lying holes, then along its
    /// straight edges, then along its smallest box. Of equal directions it is the one nearest the
    /// file's axes.
    pub fn of(brep: &Brep, directions: &[V]) -> Frame {
        let axis = vertical(directions);
        let [i, j] = others(axis);
        let unit = |k: usize| std::array::from_fn(|n| f64::from(u8::from(n == k)));
        let points = brep.faces.iter().flat_map(|f| f.vertices.iter());
        let outline = hull(points, unit(i), unit(j));
        let mut ways = by_faces(brep, [i, j], &outline);
        if ways.is_empty() {
            ways = by_edges(brep, [i, j]);
        }
        largest(&mut ways, EQUAL, |w| w.outer);
        largest(&mut ways, EQUAL, |w| w.all);
        largest(&mut ways, EQUAL, |w| -boxed(&outline, w.angle));
        if ways.is_empty() {
            ways = by_outline(&outline);
        }
        let near = ways
            .iter()
            .map(|w| w.angle)
            .min_by(|a, b| a.abs().total_cmp(&b.abs()));
        let turned = near.filter(|a| a.abs() > STRAIGHT);
        Frame(turned.map(|a| Turn {
            axis,
            sin: a.sin(),
            cos: a.cos(),
        }))
    }

    /// A point or a direction of the part laid straight, as it is in the file.
    pub fn in_file(&self, v: V) -> V {
        let Some(t) = self.0 else { return v };
        let [i, j] = others(t.axis);
        let mut out = v;
        out[i] = v[i] * t.cos - v[j] * t.sin;
        out[j] = v[i] * t.sin + v[j] * t.cos;
        out
    }

    /// A point or a direction of the file, as it is on the part laid straight.
    pub fn on_part(&self, v: V) -> V {
        let back = self.0.map(|t| Turn { sin: -t.sin, ..t });
        Frame(back).in_file(v)
    }

    /// The part laid straight, or None when it lies straight in the file.
    pub fn lay(&self, brep: &Brep) -> Option<Brep> {
        self.0?;
        // Without the rounding of the turn, so that a side is exactly along its axis again.
        let to = |v: V, unit: f64| self.on_part(v).map(|x| (x * unit).round() / unit);
        let (point, normal) = (|v: V| to(v, 1e9), |v: V| to(v, 1e12));
        let mut out = brep.clone();
        for f in &mut out.faces {
            f.vertices.iter_mut().for_each(|v| *v = point(*v));
            f.normal = normal(f.normal);
            f.origin = f.origin.map(point);
            f.axis = f.axis.map(normal);
        }
        for e in &mut out.edges {
            (e.a, e.b, e.mid) = (point(e.a), point(e.b), point(e.mid));
            e.normals = e.normals.map(|n| n.map(normal));
        }
        Some(out)
    }

    /// The places and directions of an analysis of the part laid straight, as they are in the file.
    /// The texts have them already (`Rules::at`).
    pub fn restore(&self, a: &mut Analysis) {
        let to = |v: &mut V| *v = self.in_file(*v);
        a.marks.iter_mut().for_each(|m| to(&mut m.at));
        a.setup_plan.iter_mut().for_each(|p| to(&mut p.direction));
        let holes = a.tapped.iter_mut().flat_map(|t| t.holes.iter_mut());
        holes.for_each(|h| to(&mut h.at));
    }
}

impl Rules {
    /// A place on the part in words: its point in the file's axes.
    pub fn at(&self, v: V) -> String {
        p3(self.frame.in_file(v))
    }
}

/// The directions of the upright flat faces and of the round faces that lie, seen along the
/// vertical, the largest face first.
fn by_faces(brep: &Brep, [i, j]: [usize; 2], outline: &[P]) -> Vec<Way> {
    let flat = |v: V| {
        let long = v[i].hypot(v[j]);
        (long > UPRIGHT).then(|| [v[i] / long, v[j] / long])
    };
    let seen = |f: &Face| f.vertices.iter().map(|v| [v[i], v[j]]).collect::<Vec<P>>();
    let mut faces: Vec<(&Face, P, f64)> = brep
        .faces
        .iter()
        .filter_map(|f| {
            if f.kind != "plane" {
                return Some((f, flat(f.axis?)?, 0.0));
            }
            let n = flat(f.normal)?;
            let own = seen(f);
            let far = |of: &[P]| of.iter().map(|q| along(*q, n)).fold(f64::MIN, f64::max);
            let across = [-n[1], n[0]];
            let on = !own.is_empty() && far(&own) >= far(outline) - TOL;
            let side = on && extent(&own, across) >= SIDE * extent(outline, across);
            Some((f, n, if side { f.area } else { 0.0 }))
        })
        .collect();
    faces.sort_by(|a, b| b.0.area.total_cmp(&a.0.area));
    let mut out: Vec<Way> = Vec::new();
    for (f, n, outer) in faces {
        add(&mut out, quarter(n[1].atan2(n[0])), (outer, f.area));
    }
    out
}

#[cfg(test)]
#[path = "frame_tests.rs"]
mod tests;
