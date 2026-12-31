//! The wall between a hole and a round face that the hole itself opens on, for example a cross hole
//! near the skin of a bar (MACH-HOLE-EDGE, CamCraftLabs#1618), and the edge breaks beside a hole.
//! At the mouth the wall runs out to nothing, as each hole in a round face does. So the wall counts
//! where it is square to both surfaces: at each depth the thinnest place round the hole, and of
//! these the thickest along it.
//! Provenance: our own geometry (golden section search, a textbook method).

use crate::brep::{Edge, Face};
use crate::edgegeo::MAX_CHAMFER_WIDTH;
use crate::geom::{V, add, dot, len, scale, sub};
use crate::hole_stack::{Section, Stack, facets};
use crate::hole_surface::Surface;
use crate::hole_wall::{Found, MEET, MESH, OPENS, Part, SLACK, Wall};
use crate::hole_wall_cell::golden;
use std::f64::consts::TAU;

/// The depths and the directions that are tried.
const DEPTHS: usize = 17;
const ROUND: usize = 48;
/// The thickest place is inside the hole when it is this share of the depth from both ends.
const WITHIN: f64 = 0.02;

/// The thinnest wall at one depth: the wall, from where, to where, and the lean of the face there.
type Thin = (f64, V, V, f64);

impl Part<'_> {
    /// The face is no plane and no round face along the hole: its wall changes along the hole.
    pub(crate) fn crosses(&self, hole: &Stack, f: &Face) -> bool {
        match self.surface(f) {
            Some(Surface::Flat) => false,
            Some(Surface::Round { axis, .. }) => dot(axis, hole.axis).abs() < 1.0 - 1e-4,
            None => true,
        }
    }

    /// The wall to a face that the hole opens on.
    pub(crate) fn skin(&self, hole: &Stack, f: &Face) -> Found {
        let surface = self.surface(f);
        let mut found = Found::default();
        for s in &hole.sections {
            let limit = match surface {
                Some(_) => self.min_wall - SLACK,
                None => self.min_wall + MESH,
            };
            let web = self.thickest(hole, s, f, surface);
            if let Some(web) = web.filter(|w| *w > MEET && *w < limit) {
                found.add(Wall { web, face: f.id }, surface.is_some());
            }
        }
        found
    }

    /// The thickest of the thinnest walls along one section of the hole. `None` when that is at an
    /// end of the section where the hole goes on or comes out: there is only the mouth then.
    fn thickest(&self, hole: &Stack, s: &Section, f: &Face, on: Option<Surface>) -> Option<f64> {
        let [lo, hi] = s.less(MEET).t;
        let step = (hi - lo) / (DEPTHS - 1) as f64;
        let at = |t: f64| self.thinnest(hole, s, t, f, on);
        let seen = |x: &Thin| {
            x.3 < OPENS && (on.is_none() || self.passes(hole, [x.1, x.2], x.0, |x| x == f.id))
        };
        let all = (0..DEPTHS).map(|i| lo + i as f64 * step);
        let all = all.filter_map(|t| Some((t, at(t).filter(seen)?.0)));
        let (t, web) = all.max_by(|a, b| a.1.total_cmp(&b.1))?;
        let (a, b) = ((t - step).max(lo), (t + step).min(hi));
        let (t, web) = match on {
            None => (t, web),
            Some(_) => {
                let (best, _) = golden(a, b, |t| at(t).map_or(f64::MAX, |x| -x.0));
                let found = at(best).filter(seen).map(|x| (best, x.0));
                found.filter(|x| x.1 >= web).unwrap_or((t, web))
            }
        };
        let within = |end: f64| (t - end).abs() > WITHIN * (hi - lo);
        let closed = |end: f64| self.is_closed(hole, s, end);
        let counts = |end: f64| within(end) || closed(end);
        (counts(s.t[0]) && counts(s.t[1])).then_some(web)
    }

    /// The section ends there at a flat floor or a step.
    fn is_closed(&self, hole: &Stack, s: &Section, end: f64) -> bool {
        let met = hole.met.get(s.wall).into_iter().flatten();
        let mut flat = met
            .filter_map(|f| self.brep.faces.get(*f))
            .filter(|f| f.kind == "plane" && dot(f.normal, hole.axis).abs() > 0.9999);
        flat.any(|f| {
            let on = f.vertices.first().map(|p| hole.depth(*p));
            on.is_some_and(|t| (t - end).abs() < 1e-2)
        })
    }

    /// The thinnest wall round the hole at the depth `t`.
    fn thinnest(
        &self,
        hole: &Stack,
        s: &Section,
        t: f64,
        f: &Face,
        on: Option<Surface>,
    ) -> Option<Thin> {
        let (u, v) = crate::sizes::square_to(hole.axis);
        let out = |a: f64| add(scale(u, a.cos()), scale(v, a.sin()));
        let on_wall = |a: f64| {
            let wedge = hole.wedge.map(|w| w.bounds);
            wedge.is_none_or(|w| w.iter().all(|n| dot(out(a), *n) >= 0.0))
        };
        let from = |a: f64| hole.point(t, s.radius(t), out(a));
        let lean = |n: V| dot(n, hole.axis).abs();
        let step = TAU / ROUND as f64;
        let angles = (0..ROUND).map(|i| i as f64 * step).filter(|a| on_wall(*a));
        if let Some(surface) = on {
            let off = |a: f64| surface.off(from(a)).unwrap_or(f64::MAX);
            let first = angles.min_by(|a, b| off(*a).total_cmp(&off(*b)))?;
            let (a, web) = golden(first - step, first + step, off);
            let (to, n) = surface.foot(from(a))?;
            return Some((web, from(a), to, lean(n)));
        }
        let ray = |a: f64| {
            let (o, d) = (from(a), out(a));
            let mut start = sub(
                o,
                scale(d, (0.02 * s.radius(t) + MEET).min(s.radius(t) / 2.0)),
            );
            for _ in 0..4 {
                let (t, tri) = self.mesh.hit(start, d)?;
                let tri = self.mesh.tris.get(tri)?;
                start = add(start, scale(d, t + 1e-7));
                if tri.face == f.id && dot(tri.n, d) > 0.0 {
                    return Some((dot(sub(start, o), d).max(0.0), o, start, lean(tri.n)));
                }
                if !hole.faces.contains(&tri.face) {
                    return None;
                }
            }
            None
        };
        angles.filter_map(ray).min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// The face is a chamfer or a round between the flat face at an end of the hole and a side: it
    /// takes the edge off, and the wall is the one to the side below it. It is no more than half as
    /// deep as the hole or the side.
    pub(crate) fn breaks_edge(&self, hole: &Stack, f: &Face) -> bool {
        let level = f.kind == "plane" && dot(f.normal, hole.axis).abs() < 0.05;
        let deep = self.brep.extent(f, hole.axis);
        if level || !(1e-6..=MAX_CHAMFER_WIDTH).contains(&deep) {
            return false;
        }
        let [lo, hi] = hole.span();
        let (mut end, mut side) = (false, false);
        for e in self.brep.edges.iter().filter(|e| e.faces.contains(&f.id)) {
            let other = e.faces.iter().find(|x| **x != f.id);
            let Some(g) = other.and_then(|x| self.brep.faces.get(*x)) else {
                continue;
            };
            let (Some(mine), Some(its)) = (normal_at(e, f), normal_at(e, g)) else {
                continue;
            };
            if dot(mine, its) < 0.1 {
                continue;
            }
            let lean = dot(its, hole.axis).abs();
            end |= lean > 0.6;
            let tall = self.brep.extent(g, hole.axis).max(hi - lo);
            side |= lean < OPENS && 2.0 * deep <= tall + 1e-6;
        }
        end && side
    }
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
    let near = |at: &V| len(sub(*at, e.mid));
    let all = facets(f).filter(|(n, _)| len(*n) > 1e-12);
    let (n, _) = all.min_by(|a, b| near(&a.1).total_cmp(&near(&b.1)))?;
    Some(crate::geom::unit(n))
}
