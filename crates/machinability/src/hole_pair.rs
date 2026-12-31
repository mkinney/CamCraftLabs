//! The least wall between two holes at any angle (MACH-HOLE-EDGE, CamCraftLabs#1618), and which walls
//! between two holes a finding tells already. Two holes that meet have no wall where they do; the
//! parts of one that the other does not reach have: a drilling that ends in the narrow part of a
//! counterbored hole leaves a wall under the step.
//! Provenance: our own geometry (each hole is measured to the walls and steps of the other one).

use crate::geom::{V, add, dot, len, scale, sub, unit};
use crate::hole_stack::{Section, Stack};
use crate::hole_wall::{Found, MESH, Part, Wall};
use crate::hole_wall_cell::Way;
use std::collections::{BTreeMap, BTreeSet};

/// Two ways to measure one wall differ by this much at most (mm), by rounding.
pub(crate) const SAME: f64 = 1e-3;

/// Two flat faces make a corner from this angle on (cosine, 75 degrees).
const CORNER: f64 = 0.2588;
/// The way to a face makes this angle with it at least (sine, 3 degrees).
const AWAY: f64 = 0.05;
/// A place is in a hole when it is this far inside its wall (mm).
const WITHIN: f64 = 1e-3;

impl Part<'_> {
    /// The two faces are one side of the part: the same face, or one next to it that goes on from it,
    /// as a chamfer or a round does. Two flat faces with 75 degrees or more between them are two sides.
    pub(crate) fn one_side(&self, a: usize, b: usize) -> bool {
        let face = |i: usize| self.brep.faces.get(i).filter(|f| f.kind == "plane");
        let corner = face(a).zip(face(b));
        let corner = corner.is_some_and(|(a, b)| dot(a.normal, b.normal) < CORNER);
        a == b || self.next.meet(a, b) && !corner
    }

    /// The least wall between two holes, seen from each of them, without the parts of their walls
    /// that meet the other hole; `None` when they are parallel cylinders side by side, for which the
    /// distance of the axes is enough.
    pub(crate) fn between(&self, a: &Stack, b: &Stack) -> Option<Found> {
        let parallel = dot(a.axis, b.axis).abs() > 1.0 - 1e-6;
        if parallel && side_by_side(a, b) {
            return None;
        }
        let one_way = |from: &Stack, to: &Stack| {
            let walls = to.faces.iter().chain(&to.steps);
            let walls = walls.filter(|f| !to.runs_out(**f, from));
            let walls = walls.filter_map(|f| self.brep.faces.get(*f));
            let looks = walls.map(|f| {
                let mut parts = self.square_parts(from, &from.sections, f);
                let near = from.sections.iter().chain(&from.ends);
                parts.extend(near.map(|s| (*s, Way::Near)));
                (self.look(from, f, parts), f)
            });
            self.search(from, looks.collect(), Some(to))
        };
        let mut one = one_way(a, b);
        one.join(one_way(b, a));
        Some(one)
    }
}

impl Stack {
    /// The two holes meet, and the way from the other one to a place on this one with the normal `n`
    /// comes out in the part of the wall that they share, or runs along it: there is the open of this
    /// hole before the place, and no wall ends there.
    pub fn is_open_before(&self, other: &Stack, [from, to]: [V; 2], n: V) -> bool {
        let shared = |s: &&Section| self.walls[s.wall].iter().any(|f| other.beside.contains(f));
        let mut shared = self.sections.iter().filter(shared).peekable();
        let way = sub(to, from);
        let (over, along) = (self.across(from), dot(way, self.axis));
        let side = sub(way, scale(self.axis, along));
        // Where on the way it is nearest to the axis.
        let nearest = -dot(over, side) / dot(side, side).max(1e-18);
        let inside = |s: &Section| {
            // The part of the way at the depths of this section.
            let at = |t: f64| (t - self.depth(from)) / along;
            let [a, b] = if along.abs() < 1e-9 {
                let here = s.t[0] < self.depth(from) && self.depth(from) < s.t[1];
                if here { [0.0, 1.0] } else { return false }
            } else {
                let [a, b] = s.t.map(at);
                [a.min(b).max(0.0), a.max(b).min(1.0)]
            };
            let within = |k: f64| {
                let p = add(from, scale(way, k));
                len(self.across(p)) < s.radius(self.depth(p)) - WITHIN
            };
            a < b && [a, b, nearest.clamp(a, b)].into_iter().any(within)
        };
        shared.peek().is_some() && (dot(unit(way), n) < AWAY || shared.any(inside))
    }

    /// The faces with which this hole narrows down to its end (a drill point, a ball, a round), past a
    /// part of its wall where the other one comes out. That part and such an end are one convex body, as
    /// each bore of the other hole is: from the place where the two meet the material between them
    /// only gets thicker, and the end has no thinnest place of its own. (A step of the other hole is
    /// measured from this one.)
    fn ends_past(&self, other: &Stack) -> BTreeSet<usize> {
        let shared = |s: &&Section| self.walls[s.wall].iter().any(|f| other.beside.contains(f));
        let mut out = BTreeSet::new();
        for (s, up) in self
            .sections
            .iter()
            .filter(shared)
            .flat_map(|s| [(s, false), (s, true)])
        {
            // From the near end of a section to its far one, and how fast it widens on the way.
            let ends = |s: &Section| {
                let [a, b] = [0, 1].map(|k| [s.t[k], s.r[k]]);
                if up { [a, b] } else { [b, a] }
            };
            let widens = |s: &Section| {
                let [a, b] = ends(s);
                (b[1] - a[1]) / (b[0] - a[0]).abs().max(1e-9)
            };
            let (mut at, mut slope) = (ends(s)[1], widens(s));
            let next = |at: [f64; 2], slope: f64| {
                self.sections.iter().find(|q| {
                    let a = ends(q)[0];
                    let on = (a[0] - at[0]).abs() < SAME && (a[1] - at[1]).abs() < 10.0 * SAME;
                    on && q.t[1] > q.t[0] && widens(q) <= slope + SAME
                })
            };
            while let Some(q) = next(at, slope) {
                out.extend(self.walls[q.wall].iter().copied());
                (at, slope) = (ends(q)[1], widens(q));
            }
        }
        out
    }

    /// The faces of the part of the wall that has this face.
    pub fn wall_of(&self, face: usize) -> &[usize] {
        let wall = self.walls.iter().find(|w| w.contains(&face));
        wall.map_or(&[], Vec::as_slice)
    }

    /// The material between the other hole and this face runs out to nothing where the two meet.
    pub fn runs_out(&self, face: usize, other: &Stack) -> bool {
        self.meets(face, other) || self.ends_past(other).contains(&face)
    }

    /// The other hole comes out in the part of the wall that has this face.
    fn meets(&self, face: usize, other: &Stack) -> bool {
        let wall = self.wall_of(face);
        other.beside.contains(&face) || wall.iter().any(|f| other.beside.contains(f))
    }
}

/// Two parallel holes, each of one plain bore, that share some depth.
fn side_by_side(a: &Stack, b: &Stack) -> bool {
    let one =
        |s: &Stack| s.sections.len() == 1 && !s.taper && s.sections[0].r[0] == s.sections[0].r[1];
    let [lo, hi] = a.span();
    let ends = b.span().map(|t| a.depth(add(b.origin, scale(b.axis, t))));
    let shared = hi.min(ends[0].max(ends[1])) - lo.max(ends[0].min(ends[1]));
    one(a) && one(b) && shared > 1e-6
}

/// The walls between two holes or cuts that a finding names, and those that are said to be not
/// measured. A check leaves a face out because "the other hole tells this wall" only when it is in
/// here.
pub(crate) struct Told {
    /// The holes and cuts (their places in the list) that a face belongs to.
    of: BTreeMap<usize, Vec<usize>>,
    walls: Vec<([usize; 2], f64)>,
    unsure: Vec<Unsure>,
}

/// A sentence about a wall that is not measured: the hole, the holes that the face belongs to, the
/// number from the mesh.
struct Unsure {
    from: usize,
    to: Vec<usize>,
    web: f64,
    text: String,
}

impl Told {
    pub fn new<'a>(all: impl Iterator<Item = &'a Stack>) -> Told {
        let mut of: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (i, h) in all.enumerate() {
            for f in h.faces.iter().chain(&h.floors).chain(&h.steps) {
                of.entry(*f).or_default().push(i);
            }
        }
        let (walls, unsure) = (Vec::new(), Vec::new());
        Told { of, walls, unsure }
    }

    pub fn owners(&self, face: usize) -> &[usize] {
        self.of.get(&face).map_or(&[], Vec::as_slice)
    }

    /// The wall `web` between two of them is told.
    pub fn pair(&mut self, a: usize, b: usize, web: f64) {
        self.walls.push(([a, b], web));
    }

    /// The wall `web` between one of them and a face is told.
    pub fn side(&mut self, a: usize, face: usize, web: f64) {
        let others = self.owners(face).iter().filter(|b| **b != a);
        let new: Vec<_> = others.map(|b| ([a, *b], web)).collect();
        self.walls.extend(new);
    }

    /// The wall between a hole and the face is said to be not measured.
    pub fn unsure(&mut self, from: usize, said: Option<(Wall, String)>) {
        let Some((Wall { web, face }, text)) = said else {
            return;
        };
        let to = self.owners(face).to_vec();
        self.unsure.push(Unsure {
            from,
            to,
            web,
            text,
        });
    }

    /// Something is told about the wall between the two.
    pub fn knows(&self, a: usize, b: usize) -> bool {
        let pair =
            |u: &Unsure| u.from == a && u.to.contains(&b) || u.from == b && u.to.contains(&a);
        self.has(a, b, f64::MAX) || self.unsure.iter().any(pair)
    }

    /// The sentences, without those about two holes with a finding for a wall that is as thin.
    pub fn sentences(self) -> Vec<String> {
        let news = |u: &&Unsure| !u.to.iter().any(|b| self.has(u.from, *b, u.web + MESH));
        let all = self.unsure.iter().filter(news);
        all.map(|u| u.text.clone()).collect()
    }

    /// A wall between the two that is no thicker than `web` is told.
    pub fn has(&self, a: usize, b: usize, web: f64) -> bool {
        let mut all = self.walls.iter();
        all.any(|(of, w)| (*of == [a, b] || *of == [b, a]) && *w <= web + SAME)
    }

    /// The wall `web` from the hole `a` to a face of another one is told.
    pub fn has_side(&self, a: usize, face: usize, web: f64) -> bool {
        self.owners(face).iter().any(|b| self.has(a, *b, web))
    }
}
