//! Cones and rounds that lie wholly outside the circle of a drill (CamCraftLabs#1617, drill_room.rs):
//! a countersink about the axis of its hole, on a level face or a sloped one, and a rounded mouth.
//! The answer comes from the true surface and the true edge on the face beside it, not from the
//! straight lines of the mesh.
//! Provenance: our own code on school geometry (a line of a cone cut by a plane or a cylinder).

use crate::brep::{Brep, Face};
use crate::cones::tilt_cos;
use crate::cyl::CylGroup;
use crate::geom::{V, add, cross, dot, len, scale, sub, unit};
use crate::outlines::{joined, spot};
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};

/// A corner this near a surface lies on it, in mm: ten times the accuracy that files give.
const ON: f64 = 1e-4;
/// Points looked at on the true edge between two corners of the mesh. A step of the mesh is about
/// 0.3 rad at most, so what lies between two of them is off by less than 1e-4 of the radius.
const BETWEEN: usize = 32;

/// Corners of a round nearer to each other than twice this share of the radius of its tube do not
/// tell where the middle of the tube is: the arc between them turns by 0.1 degrees (our own bound).
const SHORT: f64 = 1e-3;
/// A facet smaller than this share of the largest one of its face may point anywhere (our own bound).
const SLIVER: f64 = 0.01;

/// A face whose corners all lie further from the axis than this many radii of the hole has no line
/// inside its circle: one step of the mesh would have to span two thirds of a half turn.
const FAR: f64 = 2.0;

/// The axis of a hole with two axes square to it.
struct Frame {
    o: V,
    z: V,
    x: V,
    y: V,
}

/// A true cone about the axis: its radius at the height h is `wide * (h - tip)`.
struct Cone {
    wide: f64,
    tip: f64,
}

/// A point about the axis.
struct Round {
    high: f64,
    r: f64,
    turn: f64,
}

impl Frame {
    fn new(g: &CylGroup) -> Frame {
        let z = unit(g.axis);
        let across = if z[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let x = unit(cross(z, across));
        let y = cross(z, x);
        let o = g.centre;
        Frame { o, z, x, y }
    }

    fn round(&self, p: V) -> Round {
        let w = sub(p, self.o);
        let (x, y) = (dot(w, self.x), dot(w, self.y));
        Round {
            high: dot(w, self.z),
            r: x.hypot(y),
            turn: y.atan2(x),
        }
    }
}

/// The true cone of `f`, when each of `corners` lies on one about the axis of `at`.
fn cone(brep: &Brep, f: &Face, at: &Frame, corners: &[V]) -> Option<Cone> {
    let sin = tilt_cos(brep, f.id, at.z)?.abs();
    let steep = sin / (1.0 - sin * sin).sqrt();
    let seen: Vec<Round> = corners.iter().map(|p| at.round(*p)).collect();
    let low = seen.iter().min_by(|a, b| a.r.total_cmp(&b.r))?;
    let high = seen.iter().max_by(|a, b| a.r.total_cmp(&b.r))?;
    let wide = if high.high > low.high { steep } else { -steep };
    if !(wide.is_finite() && steep > 1e-3) {
        return None;
    }
    let tip = low.high - low.r / wide;
    let on = |c: &Round| (wide * (c.high - tip) - c.r).abs() < ON;
    seen.iter().all(on).then_some(Cone { wide, tip })
}

/// The radii at which the line of the cone at the angle `t` meets the surface of `f`, a plane or a
/// cylinder; none for another surface.
fn meets(c: &Cone, at: &Frame, f: &Face, t: f64) -> Vec<f64> {
    let Some(o) = f.origin else {
        return Vec::new();
    };
    // The line of the cone: from its tip, this way for each mm of height.
    let tip = add(at.o, scale(at.z, c.tip));
    let out = add(scale(at.x, t.cos()), scale(at.y, t.sin()));
    let way = add(at.z, scale(out, c.wide));
    let from = sub(tip, o);
    let ups = match (f.kind.as_str(), f.axis, f.radius) {
        ("plane", ..) => {
            let n = unit(f.normal);
            vec![-dot(from, n) / dot(way, n)]
        }
        ("cylinder", Some(a), Some(r)) => {
            let a = unit(a);
            let square = |v: V| sub(v, scale(a, dot(v, a)));
            let (p, d) = (square(from), square(way));
            let (qa, qb, qc) = (dot(d, d), dot(p, d), dot(p, p) - r * r);
            let root = (qb * qb - qa * qc).sqrt();
            vec![(-qb - root) / qa, (-qb + root) / qa]
        }
        _ => Vec::new(),
    };
    let radii = ups.into_iter().map(|h| c.wide * h);
    radii.filter(|r| r.is_finite()).collect()
}

/// The least radius of the true edge of the cone from `a` to `b`, which lies on one of the faces
/// `beside`; None when that is not known.
fn least(c: &Cone, at: &Frame, beside: &[&Face], [a, b]: [V; 2]) -> Option<f64> {
    let (a, b) = (at.round(a), at.round(b));
    let turn = (b.turn - a.turn + PI).rem_euclid(TAU) - PI;
    let ends = a.r.min(b.r);
    // A line of the cone itself, such as its seam.
    if (turn * a.r.max(b.r)).abs() < ON {
        return Some(ends);
    }
    let near = |f: &Face, t: f64, r: f64| {
        let off = |x: &f64| (x - r).abs();
        let found = meets(c, at, f, t).into_iter();
        found.min_by(|x, y| off(x).total_cmp(&off(y)))
    };
    let along = |f: &&Face| {
        let on = |p: &Round| near(f, p.turn, p.r).is_some_and(|x| (x - p.r).abs() < ON);
        if !(on(&a) && on(&b)) {
            return None;
        }
        let (mut last, mut low) = (a.r, ends);
        for i in 1..BETWEEN {
            last = near(f, a.turn + turn * i as f64 / BETWEEN as f64, last)?;
            low = low.min(last);
        }
        Some(low)
    };
    beside.iter().filter_map(along).reduce(f64::min)
}

/// The sides of the triangles of `f` that belong to one triangle only: its edges in the mesh.
fn border(f: &Face) -> Vec<[V; 2]> {
    let mut sides: HashMap<_, ([V; 2], usize)> = HashMap::new();
    for t in &f.triangles {
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            let (Some(a), Some(b)) = (f.vertices.get(t[i]), f.vertices.get(t[j])) else {
                continue;
            };
            let (p, q) = (spot(*a), spot(*b));
            let key = if p <= q { (p, q) } else { (q, p) };
            sides.entry(key).or_insert(([*a, *b], 0)).1 += 1;
        }
    }
    let once = sides.into_values().filter(|(_, n)| *n == 1);
    once.map(|(line, _)| line).collect()
}

/// The least radius of the round `f`, a torus about the axis of `at` with all of `corners` on it;
/// None when they do not tell it.
fn inmost(f: &Face, at: &Frame, corners: &[V]) -> Option<f64> {
    let (tube, hollow) = (f.radius?, f.concave?);
    let seen: Vec<Round> = corners.iter().map(|p| at.round(*p)).collect();
    let low = seen.iter().min_by(|a, b| a.r.total_cmp(&b.r))?;
    let high = seen.iter().max_by(|a, b| a.r.total_cmp(&b.r))?;
    // The two circles of the radius `tube` through both; the metal tells which one it is.
    let (dr, dz) = (high.r - low.r, high.high - low.high);
    let half = dr.hypot(dz) / 2.0;
    let long = (tube * tube - half * half).max(0.0).sqrt();
    let mid = ((low.r + high.r) / 2.0, (low.high + high.high) / 2.0);
    let facet = |t: &[usize; 3]| {
        let [a, b, c] = [
            f.vertices.get(t[0])?,
            f.vertices.get(t[1])?,
            f.vertices.get(t[2])?,
        ];
        let point = at.round(scale(add(*a, add(*b, *c)), 1.0 / 3.0));
        let normal = cross(sub(*b, *a), sub(*c, *a));
        let out = add(scale(at.x, point.turn.cos()), scale(at.y, point.turn.sin()));
        Some((dot(normal, out), dot(normal, at.z), point))
    };
    let facets: Vec<(f64, f64, Round)> = f.triangles.iter().filter_map(facet).collect();
    if half < SHORT * tube {
        // Too near each other to tell the middle of the tube. All corners of a whole ring are so:
        // they are what the mesh leaves of its seam, one circle. But where each facet lies between
        // them too, the face is a short strip, which rises over its chord by next to nothing.
        let level = |p: &Round| (p.high - mid.1).abs() <= half + ON;
        let strip = facets.iter().all(|x| level(&x.2) && x.2.r > low.r / 2.0);
        return (strip && seen.iter().all(level)).then_some(low.r - (tube - long));
    }
    let up = long / (2.0 * half);
    // Each facet tells on which side of the surface the metal lies, without the slivers.
    let size = |(nr, nz, _): &(f64, f64, Round)| nr.hypot(*nz);
    let largest = facets.iter().map(size).fold(0.0, f64::max);
    let large: Vec<_> = facets
        .iter()
        .filter(|x| size(x) > SLIVER * largest)
        .collect();
    // Where they rule out neither, the ring may be the one that lies further in.
    let fits = [up, -up].into_iter().filter_map(|up| {
        let (r, z) = (mid.0 - up * dz, mid.1 + up * dr);
        let on = |p: &Round| ((p.r - r).hypot(p.high - z) - tube).abs() < ON;
        let away = |(nr, nz, p): &&(f64, f64, Round)| nr * (p.r - r) + nz * (p.high - z) > 0.0;
        let right = large.iter().all(|x| away(x) != hollow);
        (right && seen.iter().all(on)).then_some(r - tube)
    });
    fits.reduce(f64::min)
}

/// The cones and rounds of `rims`, faces of `brep`, about the axis of the hole `g` that lie wholly
/// outside its circle, and the lines of the mesh for their edges: where such a line runs inside the
/// circle it is no metal. `same` is the length that counts as none.
pub fn outside(brep: &Brep, rims: &[&Face], g: &CylGroup, same: f64) -> (Vec<usize>, Vec<[V; 2]>) {
    let at = Frame::new(g);
    let circle = g.radius - same;
    let (mut faces, mut lines) = (Vec::new(), Vec::new());
    for f in rims {
        // A first look that costs little: a face that comes near the axis is not outside, and one
        // that begins far from it is no rim of this hole.
        let off = |v: &V| len(cross(sub(*v, at.o), at.z));
        let nearest = f.vertices.iter().map(off).fold(f64::MAX, f64::min);
        if !(0.5 * g.radius..FAR * g.radius).contains(&nearest) {
            continue;
        }
        let edges = joined(&border(f));
        let corners: Vec<V> = edges.iter().flatten().copied().collect();
        if corners.iter().any(|p| at.round(*p).r < circle) {
            continue;
        }
        let clear = if f.kind == "torus" {
            inmost(f, &at, &corners).is_some_and(|r| r >= circle)
        } else {
            cone(brep, f, &at, &corners).is_some_and(|c| {
                let of_cone = brep.edges.iter().filter(|e| e.faces.contains(&f.id));
                let beside = of_cone.flat_map(|e| &e.faces).filter(|x| **x != f.id);
                let beside: Vec<&Face> = beside.filter_map(|x| brep.faces.get(*x)).collect();
                // The radius of a cone grows along it, so its least one lies on an edge.
                let least = |line: &[V; 2]| least(&c, &at, &beside, *line);
                edges.iter().all(|l| least(l).is_some_and(|r| r >= circle))
            })
        };
        if clear {
            faces.push(f.id);
            lines.extend(edges);
        }
    }
    (faces, lines)
}
