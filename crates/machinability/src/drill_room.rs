//! Room for a drill in its own hole (CamCraftLabs#1617): the wall of a round hole that is smaller
//! than the smallest tool of the settings is cut by a drill that comes down the hole's axis, not by
//! the side of that tool. The drill needs its whole circle free, not only some points of it.
//! Provenance: our own geometry (the shadow of the mesh on the circle of the drill); no published rule.

use crate::brep::{Brep, Face};
use crate::cyl::{self, CylGroup};
use crate::disc::{self, Solid};
use crate::geom::{Mesh, Sample, V, cross, dot, len, scale, sub, unit};
use crate::hole_cross::has_full_ring;
use crate::raygrid::RayGrid;
use crate::rim::{self, Flats, Outline, Seen3};
use std::collections::HashMap;

/// A direction runs along a hole when it lies within about 1 degree of the axis: the same angle at
/// which `access` takes a facet for a wall.
const ALONG: f64 = 0.9998;
/// Two lengths closer than this are equal: in mm, or as a share of a radius above 1 mm.
const SAME: f64 = 1e-3;
/// Flats that come nearer to the axis than this share of the radius (one step of the mesh spans
/// more than a third of the turn) say nothing about the way of a drill: our own bound.
const COARSE: f64 = 0.5;

/// A hole and the round walls that its drill goes down in: its own, and those of wider steps.
struct Hole {
    group: CylGroup,
    walls: Vec<usize>,
}

/// The round holes that are smaller than the smallest tool, by the faces of their walls.
pub struct Drilled {
    holes: Vec<Hole>,
    of: HashMap<usize, usize>,
    /// By the number of a face: it is not flat.
    curved: Vec<bool>,
}

/// The way of a drill to a sample of the wall of its hole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    Free,
    Blocked,
    /// The mesh of a rim is too coarse to tell.
    Unknown,
}

/// What is known already for one direction: for each hole, the level of the highest thing in the
/// way of its drill, along that direction from the middle of the hole; None when the mesh of a rim
/// is too coarse to tell.
pub type Seen = HashMap<usize, Option<f64>>;

impl Drilled {
    /// The holes of `brep` with a radius under `tool` (mm), also those that are open on one side
    /// over a part of their depth. `mesh` is the surface of `brep`.
    pub fn new(brep: &Brep, mesh: &Mesh, tool: f64) -> Drilled {
        let (mut holes, mut of) = (Vec::new(), HashMap::new());
        for g in cyl::groups(brep) {
            if g.radius >= tool - 1e-6 || !(g.is_hole() || has_full_ring(brep, mesh, &g)) {
                continue;
            }
            of.extend(g.faces.iter().map(|f| (*f, holes.len())));
            let walls = walls(brep, &g);
            holes.push(Hole { group: g, walls });
        }
        let curved = brep.faces.iter().map(|f| f.kind != "plane").collect();
        Drilled { holes, of, curved }
    }

    /// Whether a drill as wide as the hole comes from `d` down to the sample `sm` of its wall:
    /// nothing above the sample reaches into the circle of the drill. None when `sm` is not on the
    /// wall of such a hole along `d`. `grid` holds `mesh` as seen along `d`, and `seen` the answers
    /// for `d` so far.
    pub fn reaches(
        &self,
        sm: &Sample,
        d: V,
        (mesh, grid): (&Mesh, &RayGrid),
        seen: &mut Seen,
    ) -> Option<Way> {
        let k = *self.of.get(&sm.face)?;
        let hole = self.holes.get(k)?;
        if dot(hole.group.axis, d).abs() < ALONG {
            return None;
        }
        let top = *seen
            .entry(k)
            .or_insert_with(|| hole.top(d, (mesh, grid), &self.curved));
        Some(match top {
            None => Way::Unknown,
            Some(top) if top <= dot(sub(sm.p, hole.group.centre), d) + SAME => Way::Free,
            Some(_) => Way::Blocked,
        })
    }
}

/// The hollow round walls of `brep` along the hole `g` whose circle holds that of its drill.
fn walls(brep: &Brep, g: &CylGroup) -> Vec<usize> {
    let same = SAME * g.radius.max(1.0);
    let holds = |f: &Face| {
        let (Some(o), Some(a), Some(r), Some(true)) = (f.origin, f.axis, f.radius, f.concave)
        else {
            return false;
        };
        let w = sub(o, g.centre);
        let off = len(sub(w, scale(g.axis, dot(w, g.axis))));
        dot(unit(a), g.axis).abs() > 1.0 - 1e-8 && off + g.radius <= r + same
    };
    let wider = brep.faces.iter().filter(|f| holds(f)).map(|f| f.id);
    let mut all: Vec<usize> = g.faces.iter().copied().chain(wider).collect();
    all.sort_unstable();
    all.dedup();
    all
}

impl Hole {
    /// The level along `d` of the highest thing in the circle of the drill; None when the flats of
    /// a rim are too coarse to tell.
    fn top(&self, d: V, (mesh, grid): (&Mesh, &RayGrid), curved: &[bool]) -> Option<f64> {
        let g = &self.group;
        let same = SAME * g.radius.max(1.0);
        let circle = g.radius - same;
        // Two axes square to the direction.
        let across = if d[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let u = unit(cross(d, across));
        let v = cross(d, u);
        let seen = |p: V| {
            let w = sub(p, g.centre);
            Solid {
                at: [dot(w, u), dot(w, v)],
                level: dot(w, d),
            }
        };
        let (own, near): (Vec<Seen3>, Vec<Seen3>) = grid
            .near(g.centre, g.radius)
            .into_iter()
            .filter_map(|i| mesh.tris.get(i))
            .map(|t| (t, [seen(t.a), seen(t.b), seen(t.c)]))
            .partition(|(t, _)| self.walls.contains(&t.face));
        let inside = |e: &[Solid; 2]| disc::gap(e[0].at, e[1].at) < circle;
        let mut ends = rim::outlines(&near);
        // The flats: lines of the mesh inside the circle where the true edge is on it or outside.
        let walls = own
            .iter()
            .flat_map(|(_, c)| [[c[0], c[1]], [c[1], c[2]], [c[2], c[0]]])
            .filter(inside);
        let rings = rim::rings(&near, &ends, curved, (circle, same));
        ends.retain(|o| inside(&o.ends));
        let flats = Flats::new(walls.collect(), rings);
        let deepest = flats.deepest().min(g.radius);
        if deepest < COARSE * g.radius {
            return None;
        }
        // Inside all flats there is no doubt. Between them and the circle a surface is in the way
        // only when it has an outline there that is no flat: one that covers all of it is found by
        // the first look.
        let sure = near
            .iter()
            .filter_map(|(_, c)| disc::level_in(c, deepest - same))
            .fold(f64::MIN, f64::max);
        let level = |o: &Outline| disc::level_on(o.ends[0], o.ends[1], circle);
        let rest = ends.iter().filter(|o| !flats.hold(o, same));
        Some(rest.filter_map(level).fold(sure, f64::max))
    }
}
