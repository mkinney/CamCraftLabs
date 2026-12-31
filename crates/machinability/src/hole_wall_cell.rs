//! A piece of a face beside a hole, and the thinnest wall to it (MACH-HOLE-EDGE, CamCraftLabs#1618).
//! The wall at a point of the face is its distance from the wall of the hole ([`Way`]). The mesh says
//! where the face is; the point itself is on the exact surface (`hole_surface.rs`).
//! Provenance: our own geometry; golden section search (textbook method), clipping of a convex
//! polygon by a line (Sutherland and Hodgman, 1974).

use crate::brep::Face;
use crate::geom::{V, add, cross, dot, len, scale, sub, unit};
use crate::hole_stack::{Section, Stack};
use crate::hole_surface::{Map, Surface};
use crate::hole_wall::STEEP;

/// The wall of a cut within this angle (cosine) of the flat wall that it goes over into.
const END: f64 = 0.9998;
/// Steps of a golden section search: the range is then 4e-6 of what it was.
const STEPS: usize = 26;
const GOLDEN: f64 = 0.618_033_988_749_894_9;
/// A piece that is less deep than this along the hole (mm) is model noise, no wall.
const MIN_DEPTH: f64 = 1e-3;
/// A wall across the hole is this many times the wall square to the side at most: a side leans up to
/// 75 degrees (`hole_wall.rs`), and 1 / cos 75 is 3.86.
pub(crate) const WIDEST: f64 = 3.9;

/// How a wall is measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Way {
    /// From a point of the face to the nearest point of the hole.
    Near,
    /// At one depth, square to the face. Where the hole and a leaning side end at one flat face,
    /// this is less than the way across.
    Square,
}

/// A convex piece of a face beside one section of the hole.
#[derive(Debug, Clone)]
pub(crate) struct Cell {
    pub face: usize,
    map: Map,
    edge: Vec<[f64; 2]>,
    section: Section,
    pub way: Way,
    /// The thinnest wall to the piece, and where.
    pub web: f64,
    at: [f64; 2],
    /// How often it was cut in smaller pieces.
    pub cuts: u8,
}

/// What a search needs of the hole and the face.
pub(crate) struct Look<'a> {
    pub hole: &'a Stack,
    /// The parts of its wall to measure from.
    pub parts: Vec<(Section, Way)>,
    /// The exact surface of the face; else the mesh stands for it.
    pub surface: Option<Surface>,
    pub face: usize,
    /// Walls above this do not count.
    pub limit: f64,
    /// The parts of the hole that come out at the face (`hole_mouth.rs`).
    pub mouth: Vec<Section>,
}

impl Look<'_> {
    /// The pieces of a triangle of the face that have a wall within the limit.
    pub fn cells(&self, corners: [V; 3], out: &mut Vec<Cell>) {
        let t = corners.map(|p| self.hole.depth(p));
        let seen = corners.map(|p| self.hole.across(p));
        let bulge = self.surface.map_or(0.0, |s| s.bulge(corners));
        let near = from_middle(seen, self.hole.axis) - bulge;
        let mut found: Option<(Map, [[f64; 2]; 3])> = None;
        for (section, way) in &self.parts {
            // How far the piece may reach past the wall of the hole, along it and beside it.
            let (past, far) = match way {
                Way::Near => (self.limit, self.limit),
                Way::Square => (0.0, WIDEST * self.limit),
            };
            let [lo, hi] = [section.t[0] - past, section.t[1] + past];
            let apart =
                t.iter().all(|x| *x < lo + MIN_DEPTH) || t.iter().all(|x| *x > hi - MIN_DEPTH);
            if apart || near > section.r[0].max(section.r[1]) + far {
                continue;
            }
            let Some((map, q)) = found.or_else(|| Map::new(self.surface, corners)) else {
                return;
            };
            found = Some((map, q));
            let mut edge: Vec<Corner> = (0..3)
                .map(|i| {
                    let side = |w: V| dot(self.hole.across(corners[i]), w) + past;
                    let wedge = self.hole.wedge;
                    let [a, b] = wedge.map_or([1.0; 2], |w| w.bounds.map(side));
                    (q[i], [t[i] - lo, hi - t[i], a, b])
                })
                .collect();
            for k in 0..4 {
                edge = clip(&edge, k);
            }
            let depth = |c: &Corner| c.1[0];
            let deep = edge.iter().map(depth).fold(f64::MIN, f64::max)
                - edge.iter().map(depth).fold(f64::MAX, f64::min);
            // A level face ahead of the hole has no depth at all.
            let level = t.iter().all(|x| (x - t[0]).abs() < MIN_DEPTH);
            if edge.len() > 2 && (deep >= MIN_DEPTH || level) {
                let edge = edge.into_iter().map(|c| c.0).collect();
                out.extend(self.cell(map, edge, (*section, *way), 0));
            }
        }
    }

    /// The point of the hole that belongs to a point beside it.
    fn from(&self, (section, way): (Section, Way), p: V) -> V {
        let across = self.hole.across(p);
        let wedge = self.hole.wedge.filter(|_| way == Way::Near);
        // Beside the end of the wall of a cut that end is the nearest.
        let tip = wedge.and_then(|w| {
            (0..2)
                .find(|i| dot(across, w.bounds[*i]) < 0.0)
                .map(|i| w.tips[i])
        });
        let out = tip.unwrap_or_else(|| unit(across));
        let t = self.hole.depth(p);
        let [t, r] = match way {
            Way::Near => section.nearest(t, dot(across, out)),
            Way::Square => [t, section.radius(t)],
        };
        self.hole.point(t, r, out)
    }

    /// The wall at a point of the face; 0 or less inside the hole.
    fn web(&self, map: &Map, part: (Section, Way), q: [f64; 2]) -> f64 {
        let (section, way) = part;
        let p = map.point(q);
        let t = self.hole.depth(p);
        let over = len(self.hole.across(p)) - section.radius(t);
        if section.t[1] > section.t[0] && over <= 0.0 && t >= section.t[0] && t <= section.t[1] {
            return over;
        }
        let from = self.from(part, p);
        if way == Way::Near {
            return self.counted(p, map.normal(q), len(sub(p, from)));
        }
        let lean = dot(map.normal(q), self.hole.axis);
        if lean.abs() >= STEEP {
            return over;
        }
        (over * (1.0 - lean * lean).max(0.0).sqrt()).max(map.off(q, from))
    }

    /// The piece with its thinnest wall, when that is within the limit.
    fn cell(&self, map: Map, edge: Vec<[f64; 2]>, part: (Section, Way), cuts: u8) -> Option<Cell> {
        let web = |q: [f64; 2]| self.web(&map, part, q);
        let (lo, hi) = range(edge.iter().map(|q| q[0]));
        let across = |x: f64| {
            let (a, b) = range(crossings(&edge, x));
            let (y, w) = golden(a, b, |y| web([x, y]));
            ([x, y], w)
        };
        let (x, _) = golden(lo, hi, |x| across(x).1);
        // A search that ends beside a greatest value misses the corners: they are looked at too.
        let corners = edge.iter().map(|q| (*q, web(*q)));
        let (at, web) = corners.fold(across(x), |a, b| if b.1 < a.1 { b } else { a });
        (web < self.limit).then_some(Cell {
            face: self.face,
            map,
            edge,
            section: part.0,
            way: part.1,
            web,
            at,
            cuts,
        })
    }

    /// The four smaller pieces of a cell.
    pub fn split(&self, c: &Cell) -> Vec<Cell> {
        let mut parts = vec![c.edge.clone()];
        for k in 0..2 {
            let (lo, hi) = range(c.edge.iter().map(|q| q[k]));
            let half = (lo + hi) / 2.0;
            parts = parts
                .iter()
                .flat_map(|part| {
                    [1.0, -1.0].map(|side| {
                        let to = |q: &[f64; 2]| (*q, [side * (q[k] - half), 0.0, 0.0, 0.0]);
                        let all: Vec<Corner> = part.iter().map(to).collect();
                        clip(&all, 0).into_iter().map(|x| x.0).collect::<Vec<_>>()
                    })
                })
                .filter(|part| part.len() > 2)
                .collect();
        }
        let cell = |edge| self.cell(c.map, edge, (c.section, c.way), c.cuts + 1);
        parts.into_iter().filter_map(cell).collect()
    }

    /// The way from the hole to the thinnest place, both ends moved `by` mm into their faces: a ray
    /// to an edge of a face can pass beside it.
    pub fn line(&self, c: &Cell, by: f64) -> [V; 2] {
        let p = c.place(by);
        let section = match c.way {
            Way::Near => c.section.less(by),
            Way::Square => c.section,
        };
        let mut from = self.from((section, c.way), p);
        if let Some(w) = self.hole.wedge {
            let middle = unit(add(w.tips[0], w.tips[1]));
            let (over, out) = (self.hole.across(from), self.hole.across(p));
            if w.bounds.iter().any(|n| dot(out, *n) < by) {
                let moved = unit(add(over, scale(middle, by)));
                from = self.hole.point(self.hole.depth(from), len(over), moved);
            }
        }
        [from, p]
    }
}

impl Cell {
    /// The place of the thinnest wall, moved `by` mm into the piece.
    pub fn place(&self, by: f64) -> V {
        let n = self.edge.len().max(1) as f64;
        let sum = self
            .edge
            .iter()
            .fold([0.0; 2], |s, q| [s[0] + q[0], s[1] + q[1]]);
        let to = [sum[0] / n - self.at[0], sum[1] / n - self.at[1]];
        let point = |k: f64| {
            self.map
                .point([self.at[0] + k * to[0], self.at[1] + k * to[1]])
        };
        let start = point(0.0);
        let far = len(sub(point(1.0), start));
        if far < 1e-12 {
            start
        } else {
            point((by / far).min(0.5))
        }
    }

    /// The normal of the face at the place, out of the material.
    pub fn normal(&self) -> V {
        self.map.normal(self.at)
    }
}

/// How far a triangle, seen along the axis, is from the axis: 0 when the axis goes through it.
fn from_middle(p: [V; 3], axis: V) -> f64 {
    let sides = [(0, 1), (1, 2), (2, 0)];
    let turns = sides.map(|(i, j)| dot(cross(p[i], p[j]), axis));
    if turns.iter().all(|x| *x > 0.0) || turns.iter().all(|x| *x < 0.0) {
        return 0.0;
    }
    let far = sides.map(|(i, j)| {
        let d = sub(p[j], p[i]);
        let k = (-dot(p[i], d) / dot(d, d).max(1e-18)).clamp(0.0, 1.0);
        len(add(p[i], scale(d, k)))
    });
    far.into_iter().fold(f64::MAX, f64::min)
}

/// A corner of a piece with four numbers that change evenly over it, each 0 or more inside.
type Corner = ([f64; 2], [f64; 4]);

/// The part of a convex piece where number `k` is 0 or more.
fn clip(edge: &[Corner], k: usize) -> Vec<Corner> {
    let mut out = Vec::with_capacity(edge.len() + 1);
    for (i, a) in edge.iter().enumerate() {
        let b = &edge[(i + 1) % edge.len()];
        if a.1[k] >= 0.0 {
            out.push(*a);
        }
        if a.1[k] * b.1[k] < 0.0 {
            let s = a.1[k] / (a.1[k] - b.1[k]);
            let mix = |x: f64, y: f64| x + s * (y - x);
            let mut at = [0, 1, 2, 3].map(|j| mix(a.1[j], b.1[j]));
            at[k] = 0.0;
            out.push(([mix(a.0[0], b.0[0]), mix(a.0[1], b.0[1])], at));
        }
    }
    out
}

/// Where the edge of a convex piece has the first number `x`.
fn crossings(edge: &[[f64; 2]], x: f64) -> impl Iterator<Item = f64> + '_ {
    (0..edge.len()).flat_map(move |i| {
        let (a, b) = (edge[i], edge[(i + 1) % edge.len()]);
        let wide = b[0] - a[0];
        let inside = x >= a[0].min(b[0]) && x <= a[0].max(b[0]);
        let ends = if !inside {
            [None, None]
        } else if wide.abs() < 1e-12 {
            [Some(a[1]), Some(b[1])]
        } else {
            [Some(a[1] + (x - a[0]) / wide * (b[1] - a[1])), None]
        };
        ends.into_iter().flatten()
    })
}

fn range(all: impl Iterator<Item = f64>) -> (f64, f64) {
    all.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)))
}

/// The least value of `f` between `a` and `b`, for one that falls and then rises.
pub(crate) fn golden(mut a: f64, mut b: f64, f: impl Fn(f64) -> f64) -> (f64, f64) {
    let (mut x, mut y) = (b - GOLDEN * (b - a), a + GOLDEN * (b - a));
    let (mut fx, mut fy) = (f(x), f(y));
    for _ in 0..STEPS {
        if fx <= fy {
            (b, y, fy) = (y, x, fx);
            x = b - GOLDEN * (b - a);
            fx = f(x);
        } else {
            (a, x, fx) = (x, y, fy);
            y = a + GOLDEN * (b - a);
            fy = f(y);
        }
    }
    if fx <= fy { (x, fx) } else { (y, fy) }
}

/// The thinnest place is where the round wall of a cut goes over into a flat wall, and the side is
/// parallel to that one: MACH-THIN-WALL, the check of walls between flat faces, has it.
pub(crate) fn told_by_the_flat(look: &Look, c: &Cell, f: &Face) -> bool {
    if f.kind != "plane" || look.hole.flats.is_empty() {
        return false;
    }
    let from = unit(look.hole.across(look.line(c, 0.0)[0]));
    let flats = look.hole.flats.iter();
    flats
        .filter(|m| dot(**m, f.normal) > END)
        .any(|m| dot(*m, from) > END)
}
