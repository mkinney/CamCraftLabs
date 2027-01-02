//! The short ledge that stays where a hole runs into a groove which is open to the same face, for
//! example where the sprue of a mold meets its runner (MACH-HOLE-EDGE, CamCraftLabs#1686): a note, no
//! fault. Each step of the proof can fail; then the wall stays a fault. The limits, with a part worked
//! out by hand on each side of them, are in docs/decisions/1686-short-ledge.md.
//! Provenance: our own geometry.

use crate::brep::Face;
use crate::geom::{V, dot, len, scale, sub, unit};
use crate::hole_break::LARGEST;
use crate::hole_mouth::{level, same_plane};
use crate::hole_stack::Stack;
use crate::hole_surface::Surface;
use crate::hole_wall::{MEET, Part, UPRIGHT};
use crate::hole_wall_cell::{Cell, Way};

/// A point of a face is on the wall of the hole within this (mm).
const ON: f64 = 1e-2;

impl Part<'_> {
    /// The wall from the hole to the face `f` is such a ledge:
    ///
    /// 1. The face is flat and square to the hole.
    /// 2. The part of the hole that it is measured from ends under the face, no more than `LARGEST`
    ///    under it, and no other part of the hole comes as near to the face.
    /// 3. Each face that this end meets, and each one up to `LARGEST` past it, is a side of a groove:
    ///    it goes up to the plane of the face, and hangs over the groove nowhere.
    /// 4. The groove is open there: it has a straight edge in that plane on both sides of the hole.
    pub(crate) fn is_ledge(&self, hole: &Stack, c: &Cell, f: &Face) -> bool {
        if hole.cut || hole.taper || c.way != Way::Near || !level(hole, f) {
            return false;
        }
        let out = dot(f.normal, hole.axis).signum();
        let Some(top) = f.vertices.first().map(|p| hole.depth(*p)) else {
            return false;
        };
        let under = |t: f64| (top - t) * out;
        let least = |own: bool| {
            let all = hole.sections.iter().filter(|s| (s.wall == c.wall()) == own);
            all.flat_map(|s| s.t).map(under).fold(f64::MAX, f64::min)
        };
        let high = least(true);
        if !(MEET..=LARGEST).contains(&high) || least(false) <= high + MEET {
            return false;
        }
        let Some(met) = hole.met.get(c.wall()) else {
            return false;
        };
        let radii = hole.sections.iter().filter(|s| s.wall == c.wall());
        let wide = radii.flat_map(|s| s.r).fold(0.0, f64::max);
        let mut rims: Vec<V> = Vec::new();
        for m in met.iter().filter_map(|m| self.brep.faces.get(*m)) {
            // How near to the face this one meets the hole. One with no point there is not skipped.
            let on = m.vertices.iter();
            let on = on.filter(|p| (len(hole.across(**p)) - wide).abs() < ON);
            let at = on.map(|p| under(hole.depth(*p))).reduce(f64::min);
            if at.is_some_and(|at| at > high + LARGEST) {
                continue;
            }
            let edges = self.open_edges(hole, m, f);
            if edges.is_empty() || !self.opens_up(m, f) {
                return false;
            }
            rims.extend(edges);
        }
        let both = |a: &V| rims.iter().any(|b| dot(*a, *b) < 0.0);
        rims.iter().any(both)
    }

    /// The straight edges between the face `m` and the plane of `f`: the way from the axis of the hole
    /// square to each.
    fn open_edges(&self, hole: &Stack, m: &Face, f: &Face) -> Vec<V> {
        let edges = self.edges.get(m.id).into_iter().flatten();
        let edges = edges.filter_map(|e| self.brep.edges.get(*e));
        let in_plane = |x: &usize| *x != m.id && self.is_in_plane(*x, f);
        edges
            .filter(|e| e.line && e.faces.iter().any(in_plane))
            .map(|e| {
                let (to, along) = (hole.across(e.a), unit(sub(e.b, e.a)));
                sub(to, scale(along, dot(to, along)))
            })
            .collect()
    }

    /// The side `m` of a groove hangs over it nowhere. The exact surface tells: one flat triangle of the
    /// mesh can go past the place where a round side turns back. A free surface is never sure.
    fn opens_up(&self, m: &Face, f: &Face) -> bool {
        let up = |n: V| dot(n, f.normal) >= -UPRIGHT;
        match self.surface(m) {
            Some(Surface::Flat) => up(m.normal),
            Some(round) => m
                .vertices
                .iter()
                .all(|p| round.foot(*p).is_some_and(|x| up(x.1))),
            None => false,
        }
    }

    fn is_in_plane(&self, x: usize, f: &Face) -> bool {
        self.brep.faces.get(x).is_some_and(|x| same_plane(x, f))
    }
}
