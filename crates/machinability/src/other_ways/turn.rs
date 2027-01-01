//! A turned part (CamCraftLabs#1296): round about one axis nearly everywhere, with a few flats or
//! holes beside the axis left for the mill and the drill.
//! Provenance: our own geometry; the limits are our own.

use super::{OtherWay, r3};
use crate::brep::{Brep, Face};
use crate::cyl::{self, CylGroup};
use crate::geom::{V, add, cross, dot, len, scale, sub, unit};
use crate::text::{f1, t, tr};

/// The least share of the surface beside the ends that is round about the axis. Our own number.
const ROUND: f64 = 0.8;
/// Distances within this (mm) count as the same.
const TOL: f64 = 1e-3;
/// The axes of this many of the largest round faces are tried.
const TRIED: usize = 8;
/// A normal of the mesh misses the axis by at most this share of its distance from it. A flat
/// triangle of a round face does not look exactly at the axis. Our own number.
const MISS: f64 = 0.1;
/// The turned surface lies this far to one side of the axis at most: 0 when it goes all the way
/// round, near 1 when it is on one side only. An arc of 240 degrees has 0.41 and half a ring 0.64,
/// so a slice of a ring is no turned part, and a split collar or a bar with a flat is. Our own
/// number.
const ONE_SIDED: f64 = 0.4;

pub fn find(brep: &Brep) -> Option<OtherWay> {
    let round = brep.faces.iter().filter(|f| f.concave != Some(true));
    let mut round: Vec<&Face> = round.filter(|f| f.kind == "cylinder").collect();
    round.sort_by(|a, b| b.area.total_cmp(&a.area));
    let axes = round.iter().take(TRIED);
    let axes = axes.filter_map(|f| Some((unit(f.axis?), f.origin?)));
    // The reader gives a cone and a torus no axis: then the ends of the part are square to it, and
    // it runs through the middle of the part.
    let mut ends: Vec<&Face> = brep.faces.iter().filter(|f| f.kind == "plane").collect();
    ends.sort_by(|a, b| b.area.total_cmp(&a.area));
    let (lo, hi) = brep.bbox();
    let middle = scale(add(lo, hi), 0.5);
    // A ball or a ring has neither: it is tried along the three axes of the drawing.
    let bare = round.is_empty() && ends.is_empty();
    let ends = ends.iter().take(TRIED).map(|f| (unit(f.normal), middle));
    let drawn = [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]].map(|axis| (axis, middle));
    let drawn = drawn.into_iter().filter(|_| bare);
    let mut all = axes.chain(ends).chain(drawn);
    let holes: Vec<_> = cyl::groups(brep)
        .into_iter()
        .filter(|g| g.is_hole())
        .collect();
    all.find_map(|(axis, o)| about(brep, axis, o, &holes))
}

/// True for a face that is round about the axis: each normal of its mesh looks at the axis.
pub(crate) fn revolved(f: &Face, axis: V, o: V) -> bool {
    let corners = |t: &[usize; 3]| {
        let [a, b, c] = t.map(|i| f.vertices.get(i).copied());
        Some((a?, b?, c?))
    };
    let mut seen = false;
    let good = f.triangles.iter().filter_map(corners).all(|(a, b, c)| {
        let n = cross(sub(b, a), sub(c, a));
        if len(n) < 1e-9 {
            return true;
        }
        seen = true;
        let v = sub(scale(add(add(a, b), c), 1.0 / 3.0), o);
        let far = len(sub(v, scale(axis, dot(v, axis))));
        dot(axis, cross(v, unit(n))).abs() <= MISS * far
    });
    good && seen
}

/// How far to one side of the axis the faces lie: the length of the mean of the directions from the
/// axis to their surface, each counted with its area.
fn one_sided<'a>(faces: impl Iterator<Item = &'a Face>, axis: V, o: V) -> f64 {
    let (mut sum, mut total) = ([0.0; 3], 0.0);
    for f in faces {
        for corners in &f.triangles {
            let [Some(a), Some(b), Some(c)] = corners.map(|i| f.vertices.get(i).copied()) else {
                continue;
            };
            let area = len(cross(sub(b, a), sub(c, a))) / 2.0;
            let v = sub(scale(add(add(a, b), c), 1.0 / 3.0), o);
            let out = sub(v, scale(axis, dot(v, axis)));
            total += area;
            if len(out) > TOL {
                sum = add(sum, scale(unit(out), area));
            }
        }
    }
    if total > 0.0 { len(sum) / total } else { 1.0 }
}

/// The advice for the axis through `o` along `axis`, when the part is round about it.
fn about(brep: &Brep, axis: V, o: V, holes: &[CylGroup]) -> Option<OtherWay> {
    let off = |q: V| {
        let v = sub(q, o);
        len(sub(v, scale(axis, dot(v, axis))))
    };
    let is_turned = |f: &Face| match f.kind.as_str() {
        "cylinder" => {
            f.axis.is_some_and(|a| dot(unit(a), axis).abs() > 0.9998)
                && f.origin.is_some_and(|q| off(q) < TOL)
        }
        "plane" => false,
        _ => revolved(f, axis, o),
    };
    let turned: Vec<bool> = brep.faces.iter().map(is_turned).collect();
    // The widest place is round: a pipe with a square flange is no bar.
    let widest = |all: bool| {
        let faces = brep.faces.iter().zip(&turned).filter(|(_, t)| all || **t);
        let points = faces.flat_map(|(f, _)| f.vertices.iter());
        points.map(|q| off(*q)).fold(0.0, f64::max)
    };
    let radius = widest(false);
    if radius <= 0.0 || widest(true) > radius + TOL {
        return None;
    }
    let faces = brep.faces.iter().zip(&turned).filter(|(_, t)| **t);
    if one_sided(faces.map(|(f, _)| f), axis, o) > ONE_SIDED {
        return None;
    }
    // A round hole beside the axis is a drill's work, whatever its area.
    let beside = |g: &&CylGroup| g.faces.iter().any(|&i| turned.get(i) == Some(&false));
    let holes: Vec<_> = holes.iter().filter(beside).collect();
    let (mut round, mut rest) = (0.0, 0.0);
    let mut others = 0;
    let mut left: Vec<usize> = Vec::new();
    for (f, turned) in brep.faces.iter().zip(&turned) {
        let square = f.kind == "plane" && dot(unit(f.normal), axis).abs() > 0.9998;
        if square {
            continue;
        }
        if *turned {
            round += f.area;
            continue;
        }
        left.push(f.id);
        if !holes.iter().any(|g| g.faces.contains(&f.id)) {
            rest += f.area;
            others += 1;
        }
    }
    if round < ROUND * (round + rest) {
        return None;
    }
    let along = brep.faces.iter().flat_map(|f| f.vertices.iter());
    let (lo, hi) = along
        .map(|q| dot(*q, axis))
        .fold((f64::MAX, f64::MIN), |(a, b), t| (a.min(t), b.max(t)));
    let (d, l) = (2.0 * radius, hi - lo);
    let what = tr!("way.turn.what", d = f1(d), l = f1(l));
    let rest = if left.is_empty() {
        Vec::new()
    } else {
        vec![tr!("way.turn.rest", others = others, holes = holes.len())]
    };
    // A part that the lathe finishes costs nothing more than milling it.
    let cost = if left.is_empty() {
        ""
    } else {
        t("way.turn.cost")
    };
    let mut way = OtherWay::new("turn", what, &rest, cost.into(), &["lathe"]);
    way.faces = left;
    way.size = Some([d, d, l].map(r3));
    Some(way)
}
