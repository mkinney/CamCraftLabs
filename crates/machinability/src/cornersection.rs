//! The walls round an upright corner, cut by the plane across its edge at the middle of the edge
//! (CamCraftLabs#1636): what a tool that comes along the edge has round it there.
//! Provenance: our own plane geometry. A flat wall is cut from its triangles, which are exact; a
//! cylinder along the edge gives the angles from them and the radius from its surface.

use crate::bodies;
use crate::brep::{Brep, Edge, Face, edge_dir};
use crate::cornerpath::{P, Shape, dot2, size};
use crate::geom::{V, add, cross, dot, len, scale, sub, unit};
use std::f64::consts::{PI, TAU};

/// Two directions are the same from this cosine on (as in corners.rs).
const ALONG: f64 = 0.9999;
/// Pieces of one wall nearer than this, in mm or radians, are one piece.
const JOIN: f64 = 1e-7;

/// A wall in the plane, and its face.
#[derive(Debug, Clone, Copy)]
pub struct Piece {
    pub face: usize,
    pub shape: Shape,
}

/// A place where the plane cuts a side of a triangle, and true when the side runs along the edge.
type Cut = (P, bool);

/// The plane across an edge at its middle, which is its origin.
pub struct Plane {
    origin: V,
    dir: V,
    x: V,
    y: V,
}

impl Plane {
    /// The plane across `e`; `x` is a unit vector in it.
    pub fn new(e: &Edge, x: V) -> Plane {
        let dir = edge_dir(e);
        Plane {
            origin: e.mid,
            dir,
            x,
            y: cross(dir, x),
        }
    }

    pub fn way(&self, v: V) -> P {
        [dot(v, self.x), dot(v, self.y)]
    }

    fn cut(&self, a: V, b: V) -> Option<Cut> {
        let (a, b) = (sub(a, self.origin), sub(b, self.origin));
        let (low, high) = (dot(a, self.dir), dot(b, self.dir));
        if (low < 0.0) == (high < 0.0) {
            return None;
        }
        let side = sub(b, a);
        let at = add(a, scale(side, low / (low - high)));
        Some((self.way(at), (high - low).abs() > ALONG * len(side)))
    }
}

/// The faces with their boxes and their bodies.
pub struct Section<'a> {
    brep: &'a Brep,
    boxes: Vec<(V, V)>,
    body: Vec<usize>,
}

impl<'a> Section<'a> {
    pub fn new(brep: &'a Brep) -> Section<'a> {
        let around = |f: &Face| {
            let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
            for v in &f.vertices {
                for k in 0..3 {
                    lo[k] = lo[k].min(v[k]);
                    hi[k] = hi[k].max(v[k]);
                }
            }
            (lo, hi)
        };
        Section {
            brep,
            boxes: brep.faces.iter().map(around).collect(),
            body: bodies::bodies(brep).of,
        }
    }

    /// The walls of the body of the face `own` that come within `reach` of the corner.
    pub fn walls(&self, plane: &Plane, own: usize, reach: f64) -> Vec<Piece> {
        let far = plane
            .dir
            .map(|d| reach * (1.0 - d * d).max(0.0).sqrt() + 1e-3);
        let mut out = Vec::new();
        for (i, (f, (lo, hi))) in self.brep.faces.iter().zip(&self.boxes).enumerate() {
            let near = (0..3)
                .all(|k| lo[k] <= plane.origin[k] + far[k] && hi[k] >= plane.origin[k] - far[k]);
            if near && self.body.get(i) == self.body.get(own) {
                let all = shapes(plane, f).into_iter();
                let near = all.filter(|s| size(s.nearest([0.0; 2])) <= reach);
                out.extend(near.map(|shape| Piece { face: i, shape }));
            }
        }
        out
    }
}

/// The pieces of a wall as ranges of a number along it, with those that touch joined.
fn joined(mut all: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    all.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut out: Vec<[f64; 2]> = Vec::new();
    for [from, to] in all {
        match out.last_mut() {
            Some(last) if from <= last[1] + JOIN => last[1] = last[1].max(to),
            _ => out.push([from, to]),
        }
    }
    out
}

/// The face where the plane cuts it.
fn shapes(plane: &Plane, f: &Face) -> Vec<Shape> {
    let mut cuts: Vec<[Cut; 2]> = Vec::new();
    for t in &f.triangles {
        let corner = |i: usize| f.vertices.get(t[i]).copied();
        let (Some(a), Some(b), Some(c)) = (corner(0), corner(1), corner(2)) else {
            continue;
        };
        let mut ends = [(a, b), (b, c), (c, a)]
            .into_iter()
            .filter_map(|(a, b)| plane.cut(a, b));
        if let (Some(a), Some(b)) = (ends.next(), ends.next()) {
            cuts.push([a, b]);
        }
    }
    let normal = plane.way(f.normal);
    let l = size(normal);
    match f.kind.as_str() {
        "plane" if l > 1e-6 => flat(&cuts, [normal[0] / l, normal[1] / l]),
        "cylinder" => round(plane, f, &cuts).unwrap_or_else(|| places(cuts)),
        _ => places(cuts),
    }
}

fn flat(cuts: &[[Cut; 2]], normal: P) -> Vec<Shape> {
    let Some([first, _]) = cuts.first() else {
        return Vec::new();
    };
    let (along, at) = ([-normal[1], normal[0]], dot2(normal, first.0));
    let place = |t: f64| [at * normal[0] + t * along[0], at * normal[1] + t * along[1]];
    let range = |[a, b]: &[Cut; 2]| {
        let (a, b) = (dot2(along, a.0), dot2(along, b.0));
        [a.min(b), a.max(b)]
    };
    joined(cuts.iter().map(range).collect())
        .into_iter()
        .filter(|[a, b]| b - a > JOIN)
        .map(|[a, b]| Shape::Line {
            a: place(a),
            b: place(b),
            normal,
        })
        .collect()
}

/// None when the cylinder does not run along the edge.
fn round(plane: &Plane, f: &Face, cuts: &[[Cut; 2]]) -> Option<Vec<Shape>> {
    let (axis, radius, hollow) = (unit(f.axis?), f.radius?, f.concave?);
    if radius <= 0.0 || dot(axis, plane.dir).abs() < ALONG {
        return None;
    }
    let centre = plane.way(sub(f.origin?, plane.origin));
    let angle = |c: &Cut| (c.0[1] - centre[1]).atan2(c.0[0] - centre[0]);
    let range = |[a, b]: &[Cut; 2]| {
        let (a, b) = (angle(a), angle(b));
        let turn = (b - a).rem_euclid(TAU);
        if turn <= PI {
            [a, a + turn]
        } else {
            [b, b + TAU - turn]
        }
    };
    let arc = |[from, to]: [f64; 2]| Shape::Arc {
        centre,
        radius,
        from,
        sweep: to - from,
        hollow,
    };
    let all = joined(cuts.iter().map(range).collect());
    Some(all.into_iter().map(arc).collect())
}

/// The places on another surface. Its triangles lie on it only at their corners, so the ones on sides
/// that run along the edge count, or all when there are none.
fn places(cuts: Vec<[Cut; 2]>) -> Vec<Shape> {
    let all: Vec<Cut> = cuts.into_iter().flatten().collect();
    let exact = all.iter().any(|(_, along)| *along);
    let mut out: Vec<Shape> = Vec::new();
    for (p, along) in all {
        if (along || !exact) && !out.contains(&Shape::Point(p)) {
            out.push(Shape::Point(p));
        }
    }
    out
}
