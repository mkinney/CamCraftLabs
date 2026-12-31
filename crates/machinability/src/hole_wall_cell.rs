//! A piece of a face beside a hole, and the thinnest wall to it (MACH-HOLE-EDGE, CamCraftLabs#1618).
//! The wall at a point of the face is its distance from the axis less the radius of the hole at that
//! depth. The mesh says where the face is; the point itself is on the exact surface.
//! Provenance: our own geometry; golden section search (textbook method), clipping of a convex
//! polygon by a line (Sutherland and Hodgman, 1974).

use crate::geom::{V, add, cross, dot, len, scale, sub, unit};
use crate::hole_stack::{Section, Stack};
use std::f64::consts::TAU;

/// Steps of a golden section search: the range is then 4e-6 of what it was.
const STEPS: usize = 26;
const GOLDEN: f64 = 0.618_033_988_749_894_9;
/// A piece that is less deep than this along the hole (mm) is model noise, no wall.
const MIN_DEPTH: f64 = 1e-3;

/// The exact surface of a face.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Surface {
    Flat,
    /// A cylinder or a cone: a point of the axis, the axis, the radius there and its change along it.
    Round {
        o: V,
        axis: V,
        r: f64,
        slope: f64,
    },
}

/// The two numbers of a point on a face, and the way back to the point.
#[derive(Debug, Clone, Copy)]
enum Map {
    /// Along two sides of a triangle.
    Flat { a: V, b: V, c: V },
    /// The angle and the depth on a round surface.
    Round {
        o: V,
        axis: V,
        u: V,
        v: V,
        r: f64,
        slope: f64,
    },
}

impl Map {
    fn point(&self, q: [f64; 2]) -> V {
        match *self {
            Map::Flat { a, b, c } => add(a, add(scale(b, q[0]), scale(c, q[1]))),
            Map::Round {
                o,
                axis,
                u,
                v,
                r,
                slope,
            } => {
                let out = add(scale(u, q[0].cos()), scale(v, q[0].sin()));
                add(o, add(scale(axis, q[1]), scale(out, r + slope * q[1])))
            }
        }
    }
}

/// A convex piece of a face, within the depth of one section of the hole.
#[derive(Debug, Clone)]
pub(crate) struct Cell {
    pub face: usize,
    map: Map,
    edge: Vec<[f64; 2]>,
    pub section: Section,
    /// The thinnest wall to the piece, and where.
    pub web: f64,
    at: [f64; 2],
    /// How often it was cut in smaller pieces.
    pub cuts: u8,
}

/// What a search needs of the hole and the face.
pub(crate) struct Look<'a> {
    pub hole: &'a Stack,
    pub surface: Surface,
    pub face: usize,
    /// The surface is known; else the mesh stands for it.
    pub exact: bool,
    /// Walls above this do not count.
    pub limit: f64,
}

impl Look<'_> {
    /// The pieces of a triangle of the face that have a wall within the limit.
    pub fn cells(&self, corners: [V; 3], out: &mut Vec<Cell>) {
        let t = corners.map(|p| self.hole.depth(p));
        let longest = [(0, 1), (1, 2), (2, 0)].map(|(i, j)| len(sub(corners[i], corners[j])));
        let longest = longest.into_iter().fold(0.0, f64::max);
        // Between its corners a face may bulge from the triangle by no more than this.
        let bulge = match self.surface {
            Surface::Flat => 0.0,
            Surface::Round { r, .. } => (longest * longest / (8.0 * r.max(1e-6))).min(longest),
        };
        let near = corners.map(|p| len(self.hole.across(p)));
        let near = near.into_iter().fold(f64::MAX, f64::min) - longest - bulge;
        let mut found: Option<(Map, [[f64; 2]; 3])> = None;
        for section in &self.hole.sections {
            let [lo, hi] = section.t;
            let apart =
                t.iter().all(|x| *x < lo + MIN_DEPTH) || t.iter().all(|x| *x > hi - MIN_DEPTH);
            if apart || near > section.r[0].max(section.r[1]) + self.limit {
                continue;
            }
            let Some((map, q)) = found.or_else(|| self.map(corners)) else {
                return;
            };
            found = Some((map, q));
            let mut edge: Vec<Corner> = (0..3)
                .map(|i| {
                    let side = |w: V| dot(self.hole.across(corners[i]), w);
                    let [a, b] = self.hole.wedge.map_or([1.0; 2], |w| w.map(side));
                    (q[i], [t[i] - lo, hi - t[i], a, b])
                })
                .collect();
            for k in 0..4 {
                edge = clip(&edge, k);
            }
            let depth = |c: &Corner| c.1[0];
            let deep = edge.iter().map(depth).fold(f64::MIN, f64::max)
                - edge.iter().map(depth).fold(f64::MAX, f64::min);
            if edge.len() > 2 && deep >= MIN_DEPTH {
                let edge = edge.into_iter().map(|c| c.0).collect();
                out.extend(self.cell(map, edge, *section, 0));
            }
        }
    }

    fn map(&self, [a, b, c]: [V; 3]) -> Option<(Map, [[f64; 2]; 3])> {
        let Surface::Round { o, axis, r, slope } = self.surface else {
            let map = Map::Flat {
                a,
                b: sub(b, a),
                c: sub(c, a),
            };
            return Some((map, [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]));
        };
        let middle = scale(add(a, add(b, c)), 1.0 / 3.0);
        let out = |p: V| {
            let d = sub(p, o);
            sub(d, scale(axis, dot(d, axis)))
        };
        // Angles are measured from the middle of the triangle, so that none is near half a turn.
        let u = unit(out(middle));
        if len(u) < 0.5 {
            return None;
        }
        let v = cross(axis, u);
        let q = [a, b, c].map(|p| {
            let w = out(p);
            let angle = if len(w) < 1e-6 {
                0.0
            } else {
                dot(w, v).atan2(dot(w, u))
            };
            [angle, dot(sub(p, o), axis)]
        });
        let wide = q.iter().any(|x| x[0].abs() > TAU / 4.0);
        (!wide).then_some((
            Map::Round {
                o,
                axis,
                u,
                v,
                r,
                slope,
            },
            q,
        ))
    }

    /// The piece with its thinnest wall, when that is within the limit.
    fn cell(&self, map: Map, edge: Vec<[f64; 2]>, section: Section, cuts: u8) -> Option<Cell> {
        let web = |q: [f64; 2]| {
            let p = map.point(q);
            len(self.hole.across(p)) - section.radius(self.hole.depth(p))
        };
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
            section,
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
        let cell = |edge| self.cell(c.map, edge, c.section, c.cuts + 1);
        parts.into_iter().filter_map(cell).collect()
    }
}

impl Cell {
    /// The place of the thinnest wall, moved `by` mm into the piece: a ray to an edge of a face can
    /// pass beside it.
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

    /// The normal of the surface at the place, without its sense.
    pub fn normal(&self) -> V {
        let point = |q: [f64; 2]| self.map.point(q);
        let step = 1e-4;
        let [x, y] = self.at;
        let along = |a: [f64; 2], b: [f64; 2]| sub(point(b), point(a));
        unit(cross(
            along([x - step, y], [x + step, y]),
            along([x, y - step], [x, y + step]),
        ))
    }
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
fn golden(mut a: f64, mut b: f64, f: impl Fn(f64) -> f64) -> (f64, f64) {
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
