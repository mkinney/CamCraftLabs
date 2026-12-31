//! The flats of the rims round a hole, as a drill sees them (CamCraftLabs#1617, drill_room.rs): the
//! mesh joins two corners on a round edge by a straight line, and what lies between that line and the
//! true edge is no metal. A line is a flat because it lies on such an edge, not because it is near.
//! Provenance: our own geometry on the mesh; no published rule.

use crate::disc::{self, Solid};
use crate::geom::{Tri, V, dot, len, scale, sub};
use std::collections::{BTreeMap, HashMap, HashSet};

/// A triangle of the mesh and its corners as seen along the direction.
pub type Seen3<'a> = (&'a Tri, [Solid; 3]);

/// An edge of the mesh where the shadow of a surface may end.
pub struct Outline {
    pub face: usize,
    pub ends: [Solid; 2],
}

/// The edges of `near` where the shadow of the surface may end: the edge of a face, or a fold where
/// both triangles lie on one side of it.
pub fn outlines(near: &[Seen3]) -> Vec<Outline> {
    let key = |p: V| p.map(f64::to_bits);
    let mut edges: HashMap<_, (Vec<f64>, [Solid; 2])> = HashMap::new();
    for (t, c) in near {
        let p = [key(t.a), key(t.b), key(t.c)];
        for i in 0..3 {
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            // One order for the two triangles of an edge, so that the sides compare.
            let (i, j) = if p[i] <= p[j] { (i, j) } else { (j, i) };
            let side = disc::side(c[i].at, c[j].at, c[k].at);
            let edge = edges
                .entry((t.face, p[i], p[j]))
                .or_insert_with(|| (Vec::new(), [c[i], c[j]]));
            edge.0.push(side);
        }
    }
    let inner = |sides: &[f64]| matches!(sides, [a, b] if a * b < 0.0);
    let all = edges.into_iter().filter(|(_, (sides, _))| !inner(sides));
    all.map(|((face, ..), (_, ends))| Outline { face, ends })
        .collect()
}

/// The point in space of a corner, in the axes of the look.
fn place(p: Solid) -> V {
    [p.at[0], p.at[1], p.level]
}

/// True when the point `p` lies within `same` of the line from `a` to `b`, in space.
fn on_line(p: Solid, [a, b]: [Solid; 2], same: f64) -> bool {
    let (p, a, b) = (place(p), place(a), place(b));
    let (ab, ap) = (sub(b, a), sub(p, a));
    let long = dot(ab, ab);
    let t = if long > 0.0 {
        (dot(ap, ab) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    len(sub(ap, scale(ab, t))) < same
}

/// The flats of the level round edges about the axis (the origin of the look) of the faces in
/// `near` that are not flat, such as the wide end of a countersink: three corners or more of one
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
/// corners `here`, when it is no smaller than `circle`.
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
    on.iter().zip(next).map(|(a, b)| [*a, *b]).collect()
}

/// The flats that a drill sees round its hole.
pub struct Flats {
    lines: Vec<[Solid; 2]>,
    /// The faces with a ring about the axis.
    round: HashSet<usize>,
}

impl Flats {
    /// The flats of the walls and those of the rings, each with its face.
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
    /// face with such a ring, from one to another as seen by the drill.
    pub fn hold(&self, o: &Outline, same: f64) -> bool {
        let [a, b] = o.ends;
        let along = |l: &[Solid; 2]| on_line(a, *l, same) && on_line(b, *l, same);
        let seen = |p: Solid| {
            let on = |l: &[Solid; 2]| disc::apart(p.at, l[0].at, l[1].at) < same;
            self.lines.iter().any(on)
        };
        self.lines.iter().any(along) || (self.round.contains(&o.face) && seen(a) && seen(b))
    }
}
