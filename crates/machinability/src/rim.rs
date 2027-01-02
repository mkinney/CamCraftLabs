//! The flats of the rims round a hole, as a drill sees them (CamCraftLabs#1617, drill_room.rs): the
//! mesh joins two corners on a round edge by a straight line, and what lies between that line and the
//! true edge is no metal. A line is a flat because it lies on such an edge, not because it is near.
//! Provenance: our own geometry on the mesh; no published rule.

use crate::disc::{self, Solid};
use crate::outlines::{Outline, Seen3, on_line, place};
use std::collections::{BTreeMap, HashSet};
use std::f64::consts::TAU;

/// A line of a ring that turns more than this many times the middle one of its lines is no step of
/// the ring but a straight side, such as that of a piece of a disc (our own bound).
const FAR: f64 = 2.0;

/// The flats of the level round edges about the axis (the origin of the look) of the faces in
/// `near` that are not flat, such as the round of a mouth: three corners or more of one
/// face at one level lie on one circle about the axis, no smaller than `circle`, and outlines in
/// `ends` run on the lines between neighbours of them, one line after the other. A line that meets
/// no other is no part of a ring: the rim of a cone that a round bore cuts has four corners at one
/// level. Each with its face.
pub fn rings(
    near: &[Seen3],
    ends: &[Outline],
    curved: &[bool],
    (circle, same): (f64, f64),
) -> Vec<(usize, [Solid; 2])> {
    let level = |e: &Outline| (e.ends[0].level - e.ends[1].level).abs() < same;
    let mut by_face: BTreeMap<usize, Vec<&Outline>> = BTreeMap::new();
    for e in ends {
        if curved.get(e.face) == Some(&true) && level(e) {
            by_face.entry(e.face).or_default().push(e);
        }
    }
    let mut out = Vec::new();
    for (face, edges) in by_face {
        let mut known = HashSet::new();
        let corners: Vec<Solid> = near
            .iter()
            .filter(|(t, _)| t.face == face)
            .flat_map(|(_, c)| *c)
            .filter(|p| known.insert(place(*p).map(f64::to_bits)))
            .collect();
        let mut done: Vec<f64> = Vec::new();
        for e in &edges {
            let at = e.ends[0].level;
            if done.iter().any(|x| (x - at).abs() < same) {
                continue;
            }
            done.push(at);
            let here = corners.iter().filter(|p| (p.level - at).abs() < same);
            let lines = ring(here.copied().collect(), (circle, same));
            let used = |line: &[Solid; 2]| {
                let on = |e: &&Outline| e.ends.iter().all(|p| on_line(*p, *line, same));
                edges.iter().any(on)
            };
            let lines: Vec<[Solid; 2]> = lines.into_iter().filter(used).collect();
            let meets = |l: &&[Solid; 2]| {
                let from = |m: &[Solid; 2]| place(m[1]) == place(l[0]);
                let to = |m: &[Solid; 2]| place(l[1]) == place(m[0]);
                lines.iter().any(|m| from(m) || to(m))
            };
            out.extend(lines.iter().filter(meets).map(|l| (face, *l)));
        }
    }
    out
}

/// The lines between neighbours on the widest circle about the axis through three or more of the
/// corners `here`, when it is no smaller than `circle`. A line far longer than the others is none.
fn ring(here: Vec<Solid>, (circle, same): (f64, f64)) -> Vec<[Solid; 2]> {
    let far = |p: &Solid| p.at[0].hypot(p.at[1]);
    let turn = |p: &Solid| p.at[1].atan2(p.at[0]);
    let wide = here.iter().map(far).fold(0.0, f64::max);
    let on = here.into_iter().filter(|p| far(p) > wide - same);
    let mut on: Vec<Solid> = on.collect();
    if on.len() < 3 || wide < circle {
        return Vec::new();
    }
    on.sort_by(|a, b| turn(a).total_cmp(&turn(b)));
    let next = on.iter().cycle().skip(1);
    let lines: Vec<[Solid; 2]> = on.iter().zip(next).map(|(a, b)| [*a, *b]).collect();
    let step = |l: &[Solid; 2]| (turn(&l[1]) - turn(&l[0])).rem_euclid(TAU);
    let mut steps: Vec<f64> = lines.iter().map(step).collect();
    steps.sort_by(f64::total_cmp);
    let middle = steps.get((steps.len() - 1) / 2).copied().unwrap_or(0.0);
    let near = |l: &[Solid; 2]| step(l) <= FAR * middle;
    lines.into_iter().filter(near).collect()
}

/// The flats that a drill sees round its hole.
pub struct Flats {
    lines: Vec<[Solid; 2]>,
    /// The faces with a ring about the axis.
    round: HashSet<usize>,
}

impl Flats {
    /// The flats of the walls and cones, and those of the rings, each with its face.
    pub fn new(walls: Vec<[Solid; 2]>, rings: Vec<(usize, [Solid; 2])>) -> Flats {
        let round = rings.iter().map(|(f, _)| *f).collect();
        let mut lines = walls;
        lines.extend(rings.into_iter().map(|(_, l)| l));
        Flats { lines, round }
    }

    /// How near the axis they come, in mm.
    pub fn deepest(&self) -> f64 {
        let gaps = self.lines.iter().map(|[a, b]| disc::gap(a.at, b.at));
        gaps.fold(f64::MAX, f64::min)
    }

    /// True when the outline runs on the flats: along one of them in space, or, for a fold of a
    /// face with such a ring, from one to another as seen by the drill and no further in.
    pub fn hold(&self, o: &Outline, same: f64) -> bool {
        let [a, b] = o.ends;
        let along = |l: &[Solid; 2]| on_line(a, *l, same) && on_line(b, *l, same);
        let seen = |p: Solid| {
            let on = |l: &[Solid; 2]| disc::apart(p.at, l[0].at, l[1].at) < same;
            self.lines.iter().any(on)
        };
        let fold = || o.fold && disc::gap(a.at, b.at) > self.deepest() - same;
        self.lines.iter().any(along)
            || (self.round.contains(&o.face) && fold() && seen(a) && seen(b))
    }
}
