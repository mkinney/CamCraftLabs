//! The whole shape of a hole, for the least wall beside it (MACH-HOLE-EDGE, CamCraftLabs#1618 and
//! #1620): its bores with the steps, countersinks, drill points and round rims on the same axis, as
//! sections with a radius at each depth. Also a round cut that is no whole hole: the end of a slot.
//! Provenance: our own geometry (surfaces of revolution read from the mesh points, which lie on the
//! exact surface).

use crate::brep::{Brep, Face};
use crate::cyl::CylGroup;
use crate::geom::{V, add, cross, dot, len, scale, sub, unit};
use crate::hole_cone::{cone, outline, span};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{FRAC_PI_2, TAU};

/// A ring with no gap wider than this goes all the way round (35 degrees, as in hole_open.rs).
const GAP: f64 = 35.0 * TAU / 360.0;
/// A curved outline (a round rim) is measured in at most this many conical sections.
const SECTIONS: usize = 8;
/// An arc whose wall looks to one side at least this much is in one piece, up to half a circle.
const ONE_SIDE: f64 = 0.6;

/// For each face the faces that share an edge with it.
pub(crate) struct Next(Vec<BTreeSet<usize>>);

impl Next {
    pub fn new(brep: &Brep) -> Next {
        let mut all = vec![BTreeSet::new(); brep.faces.len()];
        for e in &brep.edges {
            for (a, b) in e
                .faces
                .iter()
                .flat_map(|a| e.faces.iter().map(move |b| (a, b)))
            {
                if let Some(of) = all.get_mut(*a).filter(|_| a != b) {
                    of.insert(*b);
                }
            }
        }
        Next(all)
    }

    pub fn of(&self, face: usize) -> impl Iterator<Item = usize> + '_ {
        self.0.get(face).into_iter().flatten().copied()
    }
}

/// A part of the wall between two depths, with the radius at each: a cylinder or a cone.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Section {
    pub t: [f64; 2],
    pub r: [f64; 2],
}

impl Section {
    /// Between two points (depth, radius).
    fn new(a: [f64; 2], b: [f64; 2]) -> Section {
        Section {
            t: [a[0], b[0]],
            r: [a[1], b[1]],
        }
    }

    /// The same section, read from another face.
    fn is_like(&self, o: &Section) -> bool {
        let near = |a: [f64; 2], b: [f64; 2]| (0..2).all(|i| (a[i] - b[i]).abs() < 1e-2);
        near(self.t, o.t) && near(self.r, o.r)
    }

    /// How fast the radius changes along the axis.
    pub fn slope(&self) -> f64 {
        (self.r[1] - self.r[0]) / (self.t[1] - self.t[0])
    }

    pub fn radius(&self, t: f64) -> f64 {
        self.r[0] + (t.clamp(self.t[0], self.t[1]) - self.t[0]) * self.slope()
    }
}

/// A hole with all its walls, or a round cut.
#[derive(Debug, Clone)]
pub(crate) struct Stack {
    /// Its bores, the narrowest first: the hole is named by that one.
    pub groups: Vec<CylGroup>,
    pub origin: V,
    pub axis: V,
    pub sections: Vec<Section>,
    pub faces: Vec<usize>,
    /// The faces that meet its wall: an end, a step, the side that it breaks out of.
    pub beside: BTreeSet<usize>,
    /// No whole hole: the end of a slot, or another round cut.
    pub cut: bool,
    /// The two directions that bound the wall of a cut of up to half a circle: its wall is where
    /// both products are above 0.
    pub wedge: Option<[V; 2]>,
}

impl Stack {
    fn new(g: &CylGroup, cut: bool) -> Stack {
        Stack {
            groups: Vec::new(),
            origin: g.centre,
            axis: g.axis,
            sections: Vec::new(),
            faces: Vec::new(),
            beside: BTreeSet::new(),
            cut,
            wedge: None,
        }
    }

    pub fn depth(&self, p: V) -> f64 {
        dot(sub(p, self.origin), self.axis)
    }

    /// The part of the way from the axis to `p` across the axis.
    pub fn across(&self, p: V) -> V {
        let d = sub(p, self.origin);
        sub(d, scale(self.axis, dot(d, self.axis)))
    }

    /// Every section is a cylinder.
    pub fn is_plain(&self) -> bool {
        self.sections.iter().all(|s| s.r[0] == s.r[1])
    }

    fn same_axis(&self, g: &CylGroup) -> bool {
        dot(self.axis, g.axis).abs() > 1.0 - 1e-6 && len(self.across(g.centre)) < 1e-3
    }

    fn add_group(&mut self, brep: &Brep, g: &CylGroup) {
        let mut spans: Vec<[f64; 2]> = g
            .faces
            .iter()
            .filter_map(|f| brep.faces.get(*f))
            .map(|f| span(f.vertices.iter().map(|v| self.depth(*v))))
            .collect();
        spans.sort_by(|a, b| a[0].total_cmp(&b[0]));
        // Two holes in line, with the open between them, are two sections.
        let mut joined: Vec<[f64; 2]> = Vec::new();
        for s in spans {
            match joined.last_mut().filter(|l| s[0] <= l[1] + 1e-3) {
                Some(l) => l[1] = l[1].max(s[1]),
                None => joined.push(s),
            }
        }
        let r = [g.radius; 2];
        self.sections
            .extend(joined.into_iter().map(|t| Section { t, r }));
        self.faces.extend(&g.faces);
        self.groups.push(g.clone());
    }

    /// Adds the walls round the axis that meet the hole, one after the other. `of` gives the bore
    /// that a face belongs to.
    fn grow(&mut self, brep: &Brep, next: &Next, holes: &[CylGroup], of: &BTreeMap<usize, usize>) {
        let mut at = 0;
        while let Some(&face) = self.faces.get(at) {
            at += 1;
            for n in next.of(face) {
                if self.faces.contains(&n) {
                    continue;
                }
                let Some(f) = brep.faces.get(n) else { continue };
                // The flat step of a counterbore leads to the next bore.
                let step = f.kind == "plane" && dot(f.normal, self.axis).abs() > 0.9999;
                let over: Vec<usize> = if step { next.of(n).collect() } else { vec![n] };
                for bore in over
                    .iter()
                    .filter_map(|x| of.get(x))
                    .filter_map(|i| holes.get(*i))
                {
                    if self.same_axis(bore) && !bore.faces.iter().any(|f| self.faces.contains(f)) {
                        self.add_group(brep, bore);
                    }
                }
                if f.kind != "plane"
                    && !self.faces.contains(&n)
                    && let Some(more) = self.turned(brep, next, f)
                {
                    let known = |x: &Section| self.sections.iter().any(|s| s.is_like(x));
                    let more: Vec<Section> = more.into_iter().filter(|x| !known(x)).collect();
                    self.sections.extend(more);
                    self.faces.push(n);
                }
            }
        }
        let met = self.faces.iter().flat_map(|f| next.of(*f));
        self.beside = met.filter(|f| !self.faces.contains(f)).collect();
        self.groups.sort_by(|a, b| a.radius.total_cmp(&b.radius));
    }

    /// The sections of a wall that is turned about the axis of the hole, with the material outside.
    /// Many files have such a wall in two halves: the faces beside it with the same outline count.
    fn turned(&self, brep: &Brep, next: &Next, f: &Face) -> Option<Vec<Section>> {
        let levels = outline(self.origin, self.axis, f)?;
        let round = |p: &&V| len(self.across(**p)) > 1e-2;
        let ends = |l: &[[f64; 2]]| Section::new(*l.first()?, *l.last()?).into();
        let mine: Option<Section> = ends(&levels);
        let half = |x: &&Face| {
            let line = outline(self.origin, self.axis, x);
            let its: Option<Section> = line.and_then(|l| ends(&l));
            x.kind == f.kind && its.zip(mine).is_some_and(|(a, b)| a.is_like(&b))
        };
        let halves = next.of(f.id).filter_map(|n| brep.faces.get(n));
        let halves = halves.filter(half).chain([f]);
        if self.cut {
            let inside = |p: &V| {
                self.wedge
                    .is_none_or(|w| w.iter().all(|n| dot(self.across(*p), *n) > -1e-2))
            };
            if !f.vertices.iter().all(inside) {
                return None;
            }
        } else if !goes_round(
            self.axis,
            halves
                .flat_map(|x| x.vertices.iter().filter(round))
                .map(|p| self.across(*p)),
        ) {
            return None;
        }
        let mut out = 0.0;
        for (n, middle) in facets(f) {
            out += dot(n, self.across(middle));
        }
        if out >= 0.0 {
            return None;
        }
        let every = if f.kind == "cone" {
            levels.len() - 1
        } else {
            levels.len().div_ceil(SECTIONS)
        };
        let mut picked: Vec<[f64; 2]> = levels.iter().step_by(every.max(1)).copied().collect();
        if let Some(last) = levels.last().filter(|l| picked.last() != Some(l)) {
            picked.push(*last);
        }
        Some(
            picked
                .windows(2)
                .map(|w| Section::new(w[0], w[1]))
                .collect(),
        )
    }
}

/// The normal of each triangle of a face, as long as twice its area, and the middle of it.
fn facets(f: &Face) -> impl Iterator<Item = (V, V)> + '_ {
    f.triangles.iter().filter_map(|t| {
        let (a, b, c) = (
            *f.vertices.get(t[0])?,
            *f.vertices.get(t[1])?,
            *f.vertices.get(t[2])?,
        );
        let middle = scale(add(a, add(b, c)), 1.0 / 3.0);
        Some((cross(sub(b, a), sub(c, a)), middle))
    })
}

/// The points, seen along the axis, leave no gap wider than [`GAP`].
fn goes_round(axis: V, points: impl Iterator<Item = V>) -> bool {
    let (u, v) = crate::sizes::square_to(axis);
    let mut at: Vec<f64> = points.map(|p| dot(p, v).atan2(dot(p, u))).collect();
    at.sort_by(f64::total_cmp);
    let (Some(first), Some(last)) = (at.first(), at.last()) else {
        return false;
    };
    first + TAU - last <= GAP && at.windows(2).all(|w| w[1] - w[0] <= GAP)
}

/// The holes, each with all its bores and walls. A bore is in one of them only.
pub(crate) fn holes(brep: &Brep, next: &Next, bores: &[CylGroup]) -> Vec<Stack> {
    let of: BTreeMap<usize, usize> = bores
        .iter()
        .enumerate()
        .flat_map(|(i, g)| g.faces.iter().map(move |f| (*f, i)))
        .collect();
    let mut out: Vec<Stack> = Vec::new();
    let mut taken: BTreeSet<usize> = BTreeSet::new();
    for g in bores {
        if g.faces.iter().any(|f| taken.contains(f)) {
            continue;
        }
        let mut s = Stack::new(g, false);
        s.add_group(brep, g);
        s.grow(brep, next, bores, &of);
        taken.extend(&s.faces);
        out.push(s);
    }
    out
}

/// The conical holes with no bore: a taper, or a centre mark. `taken` are the faces of the holes.
pub(crate) fn tapers(brep: &Brep, next: &Next, taken: &BTreeSet<usize>) -> Vec<Stack> {
    let cones = brep
        .faces
        .iter()
        .filter(|f| f.kind == "cone" && !taken.contains(&f.id));
    let one = |f: &Face| {
        let (origin, axis, ..) = cone(brep, next, f)?;
        let line = outline(origin, axis, f)?;
        let (a, b) = (line.first()?, line.last()?);
        let named = CylGroup {
            faces: vec![f.id],
            axis,
            // It is named by its wide end.
            radius: a[1].max(b[1]),
            depth: b[0] - a[0],
            centre: add(origin, scale(axis, (a[0] + b[0]) / 2.0)),
            angle: TAU,
        };
        let mut s = Stack::new(&named, false);
        s.sections = s.turned(brep, next, f)?;
        s.faces.push(f.id);
        s.groups.push(named);
        s.grow(brep, next, &[], &BTreeMap::new());
        Some(s)
    };
    let mut out: Vec<Stack> = Vec::new();
    for f in cones {
        if !out.iter().any(|s| s.faces.contains(&f.id)) {
            out.extend(one(f));
        }
    }
    out
}

/// The round cuts that are no holes, from about half a circle on: the ends of slots.
pub(crate) fn cuts(brep: &Brep, next: &Next, arcs: &[CylGroup]) -> Vec<Stack> {
    let one = |g: &CylGroup| {
        let mut s = Stack::new(g, true);
        let (mut to, mut area) = ([0.0; 3], 0.0);
        for (n, _) in g
            .faces
            .iter()
            .filter_map(|f| brep.faces.get(*f))
            .flat_map(facets)
        {
            (to, area) = (sub(to, n), area + len(n));
        }
        // An arc in one piece: the mean of its directions out is sin(a) / a, a half of its angle.
        let half = (g.angle / 2.0).min(FRAC_PI_2);
        if len(to) > ONE_SIDE * area {
            let to = unit(to);
            let side = cross(g.axis, to);
            let bound = |k: f64| add(scale(to, half.sin()), scale(side, k * half.cos()));
            s.wedge = Some([bound(1.0), bound(-1.0)]);
        }
        s.add_group(brep, g);
        s.grow(brep, next, &[], &BTreeMap::new());
        s
    };
    arcs.iter().map(one).collect()
}
