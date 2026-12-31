//! The edge breaks beside a hole (MACH-HOLE-EDGE, CamCraftLabs#1618): the one kind of face that is
//! left out of the least wall, and only when it is proven to be one. All else is measured.
//! Provenance: our own geometry; the largest size is from the series of GOST 10948-64, section 2
//! (radii of rounds and chamfers: 1, 1.6, 2.5, 4 mm and so on in its first row; 45 degrees is the
//! normal angle), see docs/decisions/1618-not-measured.md.

use crate::brep::{Edge, Face};
use crate::geom::{V, dot, len, scale, sub, unit};
use crate::hole_stack::{Stack, facets};
use crate::hole_wall::{MEET, Part};

/// The largest edge break along the hole and across it (mm).
const LARGEST: f64 = 2.5;
const ROUNDING: f64 = 1e-3;
/// It leans at least this much from the hole (sine of 29 degrees, so a chamfer of 30 counts). A wall
/// with draft leans less, and is a side.
const LEANS: f64 = 0.4848;
/// The flat face at its other end is square to the hole, or nearly (sine, 70 degrees).
const FLAT: f64 = 0.94;
/// An edge lies at one depth within this (mm).
const LEVEL: f64 = 0.02;

/// What is on the other side of an edge of the face.
struct Beyond<'a> {
    face: &'a Face,
    /// The least and the greatest depth of the edge.
    at: [f64; 2],
    /// How much the other face leans from the hole there (sine).
    lean: f64,
    /// The middle of the edge, and the normal of the other face there.
    mid: V,
    normal: V,
}

impl Part<'_> {
    /// The face is a small chamfer or round that takes the edge off between a flat face and a side,
    /// and the side goes on along the hole beyond it for at least as much again: the wall there is
    /// the one to the side, which is measured. Each step of the proof can fail; then the face
    /// is measured as any other.
    pub(crate) fn breaks_edge(&self, hole: &Stack, f: &Face) -> bool {
        let deep = self.brep.extent(f, hole.axis);
        if !(1e-6..=LARGEST + ROUNDING).contains(&deep) {
            return false;
        }
        let (along, all) = facets(f).fold((0.0, 0.0), |(a, b), (n, _)| {
            (a + dot(n, hole.axis).abs(), b + len(n))
        });
        let lean = along / f64::max(all, 1e-12);
        let wide = deep * lean / (1.0 - lean * lean).max(1e-9).sqrt();
        if lean < LEANS || wide > LARGEST + LEVEL {
            return false;
        }
        let edges = self.edges.get(f.id).into_iter().flatten();
        let edges = edges.filter_map(|e| self.brep.edges.get(*e));
        let beyond: Vec<Beyond> = edges.filter_map(|e| self.beyond(hole, f, e)).collect();
        let ends = f.vertices.iter().map(|p| hole.depth(*p));
        let [lo, hi] = crate::hole_cone::span(ends);
        [(lo, hi), (hi, lo)].into_iter().any(|(end, side)| {
            let level = |t: f64| {
                let on = move |b: &&Beyond| b.at.iter().all(|x| (x - t).abs() < LEVEL);
                beyond.iter().filter(on)
            };
            let flat = |b: &Beyond| b.face.kind == "plane" && b.lean > FLAT;
            let bulges = |b: &Beyond| level(end).all(|e| bulges_out(hole, f, e, b, end, deep));
            let next =
                |b: &Beyond| b.lean < lean && bulges(b) && self.goes_on(hole, b, side, end, deep);
            level(end).count() > 0
                && level(end).all(flat)
                && level(side).count() > 0
                && level(side).all(next)
                && self.sees_a_side(hole, f, [side, end], deep, &level(side).collect::<Vec<_>>())
        })
    }

    /// The flat face lies in the plane of one that the hole opens on, and looks the same way: a file
    /// can have a mouth face in two pieces.
    pub(crate) fn goes_on_from_mouth(&self, hole: &Stack, f: &Face) -> bool {
        let same = |m: &Face| {
            let way = m.vertices.first().zip(f.vertices.first());
            let level = |(a, b): (&V, &V)| dot(sub(*b, *a), m.normal).abs() < MEET;
            m.kind == "plane" && dot(m.normal, f.normal) > 1.0 - 1e-9 && way.is_some_and(level)
        };
        let mut mouths = hole.beside.iter().filter_map(|m| self.brep.faces.get(*m));
        mouths.any(same)
    }

    fn beyond(&self, hole: &Stack, f: &Face, e: &Edge) -> Option<Beyond<'_>> {
        let other = e.faces.iter().find(|x| **x != f.id)?;
        let face = self.brep.faces.get(*other)?;
        let normal = normal_at(e, face)?;
        let t = [e.a, e.mid, e.b].map(|p| hole.depth(p));
        Some(Beyond {
            face,
            at: crate::hole_cone::span(t.into_iter()),
            lean: dot(normal, hole.axis).abs(),
            mid: e.mid,
            normal,
        })
    }

    /// The side goes on beyond the edge at `from`, away from `end`, beside the hole, for `deep`.
    fn goes_on(&self, hole: &Stack, b: &Beyond, from: f64, end: f64, deep: f64) -> bool {
        let its = crate::hole_cone::span(b.face.vertices.iter().map(|p| hole.depth(*p)));
        let span = hole.span();
        let more = if from < end {
            from - its[0].max(span[0])
        } else {
            its[1].min(span[1]) - from
        };
        more >= deep - ROUNDING
    }

    /// Where the hole is nearest to the face, the way across from it leaves the part at one of the
    /// sides, next to the face and as far beyond it as the face is deep.
    fn sees_a_side(
        &self,
        hole: &Stack,
        f: &Face,
        [side, end]: [f64; 2],
        deep: f64,
        sides: &[&Beyond],
    ) -> bool {
        let Some(out) = nearest(hole, f) else {
            return false;
        };
        let away = (side - end).signum();
        [0.05, 0.95].iter().all(|k| {
            let t = side + away * k * deep;
            let r = hole.sections.iter().filter(|s| s.t[0] <= t && t <= s.t[1]);
            let r = r.map(|s| s.radius(t)).fold(0.0, f64::max);
            let hit = self.mesh.hit(hole.point(t, r + ROUNDING, out), out);
            let face = hit.and_then(|(_, i)| self.mesh.tris.get(i)).map(|x| x.face);
            face.is_some_and(|x| sides.iter().any(|b| b.face.id == x) || self.is_side(hole, x))
        })
    }

    /// A face that stands along the hole and is no part of it.
    fn is_side(&self, hole: &Stack, face: usize) -> bool {
        let all = self.brep.faces.get(face).map(|f| {
            facets(f).fold((0.0, 0.0), |(a, b), (n, _)| {
                (a + dot(n, hole.axis).abs(), b + len(n))
            })
        });
        !hole.faces.contains(&face) && all.is_some_and(|(along, all)| along < LEANS * all)
    }
}

/// The direction from the axis of the hole to the nearest place of the face; where the hole opens on
/// it, the way that the face looks there.
fn nearest(hole: &Stack, f: &Face) -> Option<V> {
    let corner = |i: usize| f.vertices.get(i).copied();
    let mut best: Option<(f64, V, V)> = None;
    for t in &f.triangles {
        let (Some(a), Some(b), Some(c)) = (corner(t[0]), corner(t[1]), corner(t[2])) else {
            continue;
        };
        let n = crate::geom::cross(sub(b, a), sub(c, a));
        for (p, q) in [(a, b), (b, c), (c, a)].map(|(p, q)| (hole.across(p), hole.across(q))) {
            let d = sub(q, p);
            let k = (-dot(p, d) / dot(d, d).max(1e-18)).clamp(0.0, 1.0);
            let at = crate::geom::add(p, scale(d, k));
            if best.is_none_or(|b| len(at) < b.0) {
                best = Some((len(at), at, n));
            }
        }
    }
    let (far, at, n) = best?;
    let wide = hole.sections.iter().flat_map(|s| s.r).fold(0.0, f64::max);
    let to = if far > wide {
        at
    } else {
        sub(n, scale(hole.axis, dot(n, hole.axis)))
    };
    let to = unit(to);
    (dot(to, to) > 0.5).then_some(to)
}

/// The face goes back from the plane of the flat face, and from that of the side: it takes metal off.
/// In an inside corner it fills the corner up, and stands before both.
fn bulges_out(hole: &Stack, f: &Face, flat: &Beyond, side: &Beyond, end: f64, deep: f64) -> bool {
    let there = f.vertices.iter();
    let there = there.filter(|p| (hole.depth(**p) - end).abs() < LEVEL);
    let far = |p: &V| len(sub(*p, side.mid));
    let Some(p) = there.min_by(|a, b| far(a).total_cmp(&far(b))) else {
        return false;
    };
    let way = sub(*p, side.mid);
    dot(way, flat.normal) > 0.5 * deep && dot(way, side.normal) < -0.1 * deep
}

/// The normal of a face at the middle of one of its edges.
fn normal_at(e: &Edge, f: &Face) -> Option<V> {
    let place = e.faces.iter().position(|x| *x == f.id)?;
    if let Some(n) = e.normals.and_then(|n| n.get(place).copied()) {
        return Some(n);
    }
    if f.kind == "plane" {
        return Some(f.normal);
    }
    let far = |at: &V| len(sub(*at, e.mid));
    let all = facets(f).filter(|(n, _)| len(*n) > 1e-12);
    let (n, _) = all.min_by(|a, b| far(&a.1).total_cmp(&far(&b.1)))?;
    Some(unit(n))
}
