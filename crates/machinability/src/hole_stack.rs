//! The whole shape of a hole, for the least wall beside it (MACH-HOLE-EDGE, CamCraftLabs#1618 and
//! #1620): its bores with the steps, countersinks, drill points and round rims on the same axis, as
//! sections with a radius at each depth, and its flat ends. `hole_kinds.rs` makes them.
//! Provenance: our own geometry (surfaces of revolution read from the mesh points, which lie on the
//! exact surface).

use crate::brep::{Brep, Face};
use crate::cyl::CylGroup;
use crate::geom::{V, add, cross, dot, len, scale, sub};
use crate::hole_cone::{finer, outline, span};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;

/// A ring with no gap wider than this goes all the way round (35 degrees, as in hole_open.rs).
pub(crate) const GAP: f64 = 35.0 * TAU / 360.0;
/// A wall that meets a bore on its axis belongs to it when it goes round this far: a countersink that
/// is cut open at a side has another side too.
const ANY: f64 = 300.0 * TAU / 360.0;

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

    pub fn meet(&self, a: usize, b: usize) -> bool {
        self.0.get(a).is_some_and(|x| x.contains(&b))
    }
}

/// A part of the wall between two depths, with the radius at each: a cylinder or a cone. The flat
/// end of a blind hole is one too, with one depth.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Section {
    pub t: [f64; 2],
    pub r: [f64; 2],
    /// Its place in [`Stack::walls`] and [`Stack::met`].
    pub wall: usize,
}

impl Section {
    /// Between two points (depth, radius).
    fn new(a: [f64; 2], b: [f64; 2]) -> Section {
        Section {
            t: [a[0], b[0]],
            r: [a[1], b[1]],
            wall: 0,
        }
    }

    /// The same section, read from another face.
    fn is_like(&self, o: &Section) -> bool {
        let near = |a: [f64; 2], b: [f64; 2]| (0..2).all(|i| (a[i] - b[i]).abs() < 1e-2);
        near(self.t, o.t) && near(self.r, o.r)
    }

    pub fn radius(&self, t: f64) -> f64 {
        let deep = self.t[1] - self.t[0];
        if deep <= 0.0 {
            return self.r[0].max(self.r[1]);
        }
        let slope = (self.r[1] - self.r[0]) / deep;
        self.r[0] + (t.clamp(self.t[0], self.t[1]) - self.t[0]) * slope
    }

    /// The point (depth, radius) of the section nearest to one beside it.
    pub fn nearest(&self, t: f64, r: f64) -> [f64; 2] {
        let to = [self.t[1] - self.t[0], self.r[1] - self.r[0]];
        let size = to[0] * to[0] + to[1] * to[1];
        let k = ((t - self.t[0]) * to[0] + (r - self.r[0]) * to[1]) / size.max(1e-12);
        let k = k.clamp(0.0, 1.0);
        [self.t[0] + k * to[0], self.r[0] + k * to[1]]
    }

    /// The same section without `by` mm at each end.
    pub fn less(&self, by: f64) -> Section {
        let to = [self.t[1] - self.t[0], self.r[1] - self.r[0]];
        let k = (by / to[0].hypot(to[1]).max(1e-12)).min(0.25);
        let at = |s: f64| [self.t[0] + s * to[0], self.r[0] + s * to[1]];
        Section {
            wall: self.wall,
            ..Section::new(at(k), at(1.0 - k))
        }
    }
}

/// The wall of a cut of up to half a circle.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Wedge {
    /// The wall is where the products with both are above 0.
    pub bounds: [V; 2],
    /// The directions from the axis to the two ends of the wall, each on its bound.
    pub tips: [V; 2],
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
    /// The faces of each part of the wall, and the faces that this part meets.
    pub walls: Vec<Vec<usize>>,
    pub met: Vec<BTreeSet<usize>>,
    /// The flat ends of a blind hole: the faces, and one section for each.
    pub floors: Vec<usize>,
    pub ends: Vec<Section>,
    /// The flat steps between two of its bores.
    pub steps: Vec<usize>,
    /// The faces that meet its wall: an end, a step, the side that it breaks out of.
    pub beside: BTreeSet<usize>,
    /// No whole hole: the end of a slot, a hole that is open at one side, or another round cut.
    pub cut: bool,
    /// Such a cut goes all the way round: a hole through a round bar, whose mouths are not level.
    pub whole: bool,
    /// A cone with no bore. Its group has the wide radius, which it does not have at each depth.
    pub taper: bool,
    pub wedge: Option<Wedge>,
    /// Where the wall of a cut goes over into a flat wall: the direction from the axis, the face.
    pub flats: Vec<(V, usize)>,
}

impl Stack {
    pub fn new(g: &CylGroup, cut: bool) -> Stack {
        Stack {
            groups: Vec::new(),
            origin: g.centre,
            axis: g.axis,
            sections: Vec::new(),
            faces: Vec::new(),
            walls: Vec::new(),
            met: Vec::new(),
            floors: Vec::new(),
            ends: Vec::new(),
            steps: Vec::new(),
            beside: BTreeSet::new(),
            cut,
            whole: false,
            taper: false,
            wedge: None,
            flats: Vec::new(),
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

    /// The point at this depth, `r` from the axis in the direction `out`.
    pub fn point(&self, t: f64, r: f64, out: V) -> V {
        add(self.origin, add(scale(self.axis, t), scale(out, r)))
    }

    /// The point is in the hole, or no more than `by` beside its wall.
    pub fn holds(&self, p: V, by: f64) -> bool {
        let (t, r) = (self.depth(p), len(self.across(p)));
        let mut here = self.sections.iter().filter(|s| s.t[0] <= t && t <= s.t[1]);
        here.any(|s| r < s.radius(t) + by)
    }

    /// The depth of the whole hole.
    pub fn span(&self) -> [f64; 2] {
        span(self.sections.iter().flat_map(|s| s.t))
    }

    fn same_axis(&self, g: &CylGroup) -> bool {
        dot(self.axis, g.axis).abs() > 1.0 - 1e-6 && len(self.across(g.centre)) < 1e-3
    }

    pub fn add_group(&mut self, brep: &Brep, g: &CylGroup) {
        let mut spans: Vec<([f64; 2], usize)> = g
            .faces
            .iter()
            .filter_map(|f| brep.faces.get(*f))
            .map(|f| (span(f.vertices.iter().map(|v| self.depth(*v))), f.id))
            .collect();
        spans.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
        // Two holes in line, with the open between them, are two sections.
        let mut joined: Vec<([f64; 2], Vec<usize>)> = Vec::new();
        for (s, face) in spans {
            match joined.last_mut().filter(|l| s[0] <= l.0[1] + 1e-3) {
                Some(l) => {
                    l.0[1] = l.0[1].max(s[1]);
                    l.1.push(face);
                }
                None => joined.push((s, vec![face])),
            }
        }
        let r = [g.radius; 2];
        for (t, faces) in joined {
            let wall = self.walls.len();
            self.sections.push(Section { t, r, wall });
            self.walls.push(faces);
        }
        self.faces.extend(&g.faces);
        self.groups.push(g.clone());
    }

    /// Adds a face of the wall with its sections; a second half of a wall is the same wall.
    pub fn add_turned(&mut self, face: usize, more: Vec<Section>) {
        let known = |x: &Section| self.sections.iter().find(|s| s.is_like(x)).map(|s| s.wall);
        let wall = more.iter().find_map(known).unwrap_or(self.walls.len());
        let new: Vec<Section> = more.into_iter().filter(|x| known(x).is_none()).collect();
        if wall == self.walls.len() {
            self.walls.push(Vec::new());
        }
        self.walls[wall].push(face);
        self.sections
            .extend(new.into_iter().map(|x| Section { wall, ..x }));
        self.faces.push(face);
    }

    /// Adds the walls round the axis that meet the hole, one after the other. `of` gives the bore
    /// that a face belongs to.
    pub fn grow(
        &mut self,
        brep: &Brep,
        next: &Next,
        holes: &[CylGroup],
        of: &BTreeMap<usize, usize>,
    ) {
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
                    && let Some(more) = self.turned(brep, next, f, ANY)
                {
                    self.add_turned(n, more);
                }
            }
        }
        let own = |f: &usize| self.faces.contains(f);
        self.met = self
            .walls
            .iter()
            .map(|w| w.iter().flat_map(|f| next.of(*f)))
            .map(|all| all.filter(|f| !own(f)).collect())
            .collect();
        self.beside = self.met.iter().flatten().copied().collect();
        self.find_floors(brep);
        let level = |f: &&usize| {
            let face = brep.faces.get(**f);
            face.is_some_and(|f| f.kind == "plane" && dot(f.normal, self.axis).abs() > 0.9999)
        };
        let step = |f: &&usize| self.met.iter().filter(|m| m.contains(*f)).count() > 1;
        let own = |f: &&usize| next.of(**f).all(|n| self.faces.contains(&n));
        let steps = self.beside.iter().filter(level).filter(step).filter(own);
        self.steps = steps.copied().collect();
        self.groups.sort_by(|a, b| a.radius.total_cmp(&b.radius));
    }

    /// The flat faces square to the axis that lie wholly inside the wall that they meet.
    fn find_floors(&mut self, brep: &Brep) {
        let flat = self.beside.iter().filter_map(|f| brep.faces.get(*f));
        for f in flat.filter(|f| f.kind == "plane" && dot(f.normal, self.axis).abs() > 0.9999) {
            let far = f.vertices.iter().map(|p| len(self.across(*p)));
            let wide = far.fold(0.0, f64::max);
            let Some(t) = f.vertices.first().map(|p| self.depth(*p)) else {
                continue;
            };
            let end = |s: &&Section| {
                self.met.get(s.wall).is_some_and(|m| m.contains(&f.id))
                    && s.t.iter().any(|x| (x - t).abs() < 1e-3)
                    && wide <= s.radius(t) + 1e-2
            };
            let Some(wall) = self.sections.iter().find(end).map(|s| s.wall) else {
                continue;
            };
            let section = Section::new([t, 0.0], [t, wide]);
            self.ends.push(Section { wall, ..section });
            self.floors.push(f.id);
        }
    }

    /// The sections of a wall that is turned about the axis of the hole, with the material outside.
    /// Many files have such a wall in two halves: the faces beside it with the same outline count.
    /// It leaves no gap wider than `gap` round the axis.
    pub fn turned(&self, brep: &Brep, next: &Next, f: &Face, gap: f64) -> Option<Vec<Section>> {
        // The few points of a cylinder across the hole can fit an outline about its axis too.
        let across = |a: V| len(cross(a, self.axis)) > 0.1 * len(a);
        if f.kind == "cylinder" && f.axis.is_some_and(across) {
            return None;
        }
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
                    .is_none_or(|w| w.bounds.iter().all(|n| dot(self.across(*p), *n) > -1e-2))
            };
            if !f.vertices.iter().all(inside) {
                return None;
            }
        } else if !goes_round(
            self.axis,
            gap,
            halves
                .flat_map(|x| x.vertices.iter().filter(round))
                .map(|p| self.across(*p)),
        ) {
            return None;
        }
        let out: f64 = facets(f).map(|(n, at)| dot(n, self.across(at))).sum();
        if out >= 0.0 {
            return None;
        }
        let picked = if f.kind == "cone" {
            vec![*levels.first()?, *levels.last()?]
        } else {
            finer(f, &levels).unwrap_or(levels)
        };
        Some(
            picked
                .windows(2)
                .map(|w| Section::new(w[0], w[1]))
                .collect(),
        )
    }
}

/// The normal of each triangle of a face, as long as twice its area, and the middle of it.
pub(crate) fn facets(f: &Face) -> impl Iterator<Item = (V, V)> + '_ {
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

/// The points, seen along the axis, leave no gap wider than `gap`.
pub(crate) fn goes_round(axis: V, gap: f64, points: impl Iterator<Item = V>) -> bool {
    let (u, v) = crate::sizes::square_to(axis);
    let mut at: Vec<f64> = points.map(|p| dot(p, v).atan2(dot(p, u))).collect();
    at.sort_by(f64::total_cmp);
    let (Some(first), Some(last)) = (at.first(), at.last()) else {
        return false;
    };
    first + TAU - last <= gap && at.windows(2).all(|w| w[1] - w[0] <= gap)
}
