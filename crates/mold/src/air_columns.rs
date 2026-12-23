//! The space that a liquid fills, as columns (CamCraftLabs#961): vertical lines on a square grid,
//! each cut by the part's mesh into spans of liquid, and for each span the height at which its air
//! can still get out. Heights are exact on the lines; only the grid's step limits the areas.
//! Provenance: our own geometry. The way out is the widest-path form of Dijkstra's algorithm
//! (published 1959): the path to the open whose lowest passage is the highest.

use crate::voxels::Item;
use machinability::brep::Brep;
use machinability::geom::{Mesh, Tri, V, len, sub};
use std::collections::{BinaryHeap, HashMap};

/// Grid steps along the longer side of the part, seen along the pour.
const STEPS: f64 = 200.0;
/// The grid is no finer than this, mm.
const LEAST_STEP_MM: f64 = 0.05;
/// Two heights closer than this are one, mm.
const SAME_MM: f64 = 1e-7;
/// More than this share of columns that the mesh does not close: the mesh has holes.
const BAD_SHARE: f64 = 0.005;

/// Vertices are one across faces on a grid of this size, mm.
const WELD_MM: f64 = 1e-4;

/// The share of the mesh's edge length that has a triangle on one side only: 0 when it is closed.
pub(crate) fn open_share(brep: &Brep) -> f64 {
    let key = |p: V| p.map(|c| (c / WELD_MM).round() as i64);
    let mut edges: HashMap<([i64; 3], [i64; 3]), (i32, f64)> = HashMap::new();
    for f in &brep.faces {
        for t in &f.triangles {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let (Some(&a), Some(&b)) = (f.vertices.get(a), f.vertices.get(b)) else {
                    continue;
                };
                let (from, to) = (key(a), key(b));
                // The two triangles of an edge run along it in opposite ways.
                let (ends, way) = if from < to {
                    ((from, to), 1)
                } else {
                    ((to, from), -1)
                };
                let e = edges.entry(ends).or_insert((0, len(sub(a, b))));
                e.0 += way;
            }
        }
    }
    let (mut open, mut all) = (0.0, 0.0);
    for ((a, b), (ways, length)) in &edges {
        if a != b {
            all += length;
            open += if *ways == 0 { 0.0 } else { *length };
        }
    }
    if all > 0.0 { open / all } else { 0.0 }
}

/// Which side of the part's surface the liquid is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    /// Round the part: the silicone poured over the master.
    Outside,
    /// In the part's own shape: the resin or metal in the finished mold.
    Inside,
}

/// A stretch of liquid on one column, and the face that is its roof.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Span {
    pub lo: f64,
    pub hi: f64,
    pub roof: Option<usize>,
    /// The height down to which its air gets out; below every height when there is no way out.
    pub out: f64,
}

pub(crate) struct Columns {
    pub step: f64,
    n: [usize; 2],
    at: [f64; 2],
    pub spans: Vec<Span>,
    /// The first span of each column, and one more entry for the end.
    first: Vec<usize>,
    /// The column of each span.
    column: Vec<usize>,
    /// The height ranges that the surface crosses between a column and the next one along X, then
    /// along Y.
    walls: [Vec<Vec<(f64, f64)>>; 2],
}

impl Columns {
    /// The columns of a part whose pour rises along +Z. None when the mesh is not closed.
    pub fn new(mesh: &Mesh, side: Side) -> Option<Columns> {
        let size = [mesh.hi[0] - mesh.lo[0], mesh.hi[1] - mesh.lo[1]];
        let step = (size[0].max(size[1]) / STEPS).max(LEAST_STEP_MM);
        let n = size.map(|s| (s / step).ceil() as usize + 3);
        // One column of free space on each side, and an odd shift that keeps the lines off the
        // mesh's edges.
        let at = [mesh.lo[0] - step * 0.990_731, mesh.lo[1] - step * 0.989_457];
        let mut c = Columns {
            step,
            n,
            at,
            spans: Vec::new(),
            first: Vec::new(),
            column: Vec::new(),
            walls: [vec![Vec::new(); n[0] * n[1]], vec![Vec::new(); n[0] * n[1]]],
        };
        let mut hits: Vec<Vec<(f64, usize, bool)>> = vec![Vec::new(); n[0] * n[1]];
        for t in &mesh.tris {
            c.cross(t, &mut hits);
            c.section(t, 0);
            c.section(t, 1);
        }
        for w in c.walls.iter_mut().flatten() {
            w.sort_by(|a, b| b.1.total_cmp(&a.1));
        }
        let mut bad = 0;
        for (k, hit) in hits.iter_mut().enumerate() {
            c.first.push(c.spans.len());
            hit.sort_by(|a, b| a.0.total_cmp(&b.0));
            // From below, the surface is entered, left, entered: anything else is a gap in it.
            if hit.len() % 2 == 1 || hit.iter().enumerate().any(|(i, h)| h.2 != (i % 2 == 1)) {
                bad += 1;
                continue;
            }
            let ends = match side {
                Side::Inside => hit.iter().map(|h| (h.0, Some(h.1))).collect(),
                Side::Outside => {
                    let mut all = vec![(f64::NEG_INFINITY, None)];
                    all.extend(hit.iter().map(|h| (h.0, Some(h.1))));
                    all.push((f64::INFINITY, None));
                    all
                }
            };
            for pair in ends.as_chunks::<2>().0 {
                c.column.push(k);
                c.spans.push(Span {
                    lo: pair[0].0,
                    hi: pair[1].0,
                    roof: pair[1].1,
                    out: f64::NEG_INFINITY,
                });
            }
        }
        c.first.push(c.spans.len());
        (bad as f64 <= BAD_SHARE * hits.len() as f64).then_some(c)
    }

    fn line(&self, axis: usize, i: usize) -> f64 {
        self.at[axis] + i as f64 * self.step
    }

    /// The first and the last grid line of `axis` between `a` and `b`.
    fn lines(&self, axis: usize, a: f64, b: f64) -> std::ops::Range<usize> {
        let to = |x: f64| ((x - self.at[axis]) / self.step).ceil().max(0.0) as usize;
        to(a)..to(b).min(self.n[axis])
    }

    /// Adds the points where the columns cross the triangle: height, face, and whether the
    /// column leaves the part there.
    fn cross(&self, t: &Tri, hits: &mut [Vec<(f64, usize, bool)>]) {
        let p = [t.a, t.b, t.c];
        let area = |a: V, b: V, x: f64, y: f64| {
            // One order for the two ends of an edge, so that its two triangles agree on a point.
            let swap = (a[0], a[1]) > (b[0], b[1]);
            let (s, e) = if swap { (b, a) } else { (a, b) };
            let d = (e[0] - s[0]) * (y - s[1]) - (e[1] - s[1]) * (x - s[0]);
            if swap { -d } else { d }
        };
        let whole = area(p[0], p[1], p[2][0], p[2][1]);
        if whole == 0.0 {
            return;
        }
        let ends = |k: usize| {
            let v = p.map(|q| q[k]);
            (
                v.iter().copied().fold(f64::MAX, f64::min),
                v.iter().copied().fold(f64::MIN, f64::max),
            )
        };
        let (x, y) = (ends(0), ends(1));
        for i in self.lines(0, x.0, x.1) {
            for j in self.lines(1, y.0, y.1) {
                let (px, py) = (self.line(0, i), self.line(1, j));
                let w = [(1, 2), (2, 0), (0, 1)].map(|(a, b)| area(p[a], p[b], px, py));
                let sum = w[0] + w[1] + w[2];
                let inside = w.iter().all(|v| *v > 0.0) || w.iter().all(|v| *v < 0.0);
                if inside && sum != 0.0 {
                    let z = (0..3).map(|k| w[k] * p[k][2]).sum::<f64>() / sum;
                    hits[i * self.n[1] + j].push((z, t.face, whole > 0.0));
                }
            }
        }
    }

    /// Adds the triangle's cut with each vertical plane of the grid that runs along `axis`, as
    /// height ranges between neighbouring columns.
    fn section(&mut self, t: &Tri, axis: usize) {
        let (across, p) = (1 - axis, [t.a, t.b, t.c]);
        let low = p.iter().map(|q| q[across]).fold(f64::MAX, f64::min);
        let high = p.iter().map(|q| q[across]).fold(f64::MIN, f64::max);
        for j in self.lines(across, low, high) {
            let y = self.line(across, j);
            let mut ends: Vec<[f64; 2]> = Vec::with_capacity(2);
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                let (a, b) = (p[a], p[b]);
                if (a[across] < y) != (b[across] < y) {
                    let k = (y - a[across]) / (b[across] - a[across]);
                    ends.push([a[axis] + k * (b[axis] - a[axis]), a[2] + k * (b[2] - a[2])]);
                }
            }
            let [mut s, mut e] = ends[..] else { continue };
            if s[0] > e[0] {
                (s, e) = (e, s);
            }
            let slot = |x: f64| ((x - self.at[axis]) / self.step).floor().max(0.0) as usize;
            let height = |x: f64| {
                let run = e[0] - s[0];
                if run <= 0.0 {
                    s[1]
                } else {
                    s[1] + (e[1] - s[1]) * ((x - s[0]) / run).clamp(0.0, 1.0)
                }
            };
            for i in slot(s[0])..=slot(e[0]).min(self.n[axis] - 1) {
                let steep = slot(s[0]) == slot(e[0]);
                let (z0, z1) = if steep {
                    (s[1], e[1])
                } else {
                    (height(self.line(axis, i)), height(self.line(axis, i + 1)))
                };
                let at = if axis == 0 {
                    i * self.n[1] + j
                } else {
                    j * self.n[1] + i
                };
                self.walls[axis][at].push((z0.min(z1), z0.max(z1)));
            }
        }
    }

    /// The highest level at which two spans of neighbouring columns meet, when they do: under
    /// both roofs, above both floors, and clear of the surface between the columns.
    fn level(&self, a: usize, b: usize, walls: &[(f64, f64)]) -> Option<f64> {
        let (a, b) = (&self.spans[a], &self.spans[b]);
        let floor = a.lo.max(b.lo);
        let mut z = a.hi.min(b.hi);
        // Highest range first: each one that reaches up to the level pushes it down.
        for (lo, hi) in walls {
            if *hi < z - SAME_MM || z <= floor {
                break;
            }
            z = z.min(*lo);
        }
        (z > floor + SAME_MM).then_some(z)
    }

    /// The spans that meet span `s`, each with the level at which they do.
    pub fn next(&self, s: usize) -> Vec<(usize, f64)> {
        let k = self.column[s];
        let (i, j) = (k / self.n[1], k % self.n[1]);
        let mut near = Vec::with_capacity(4);
        if i + 1 < self.n[0] {
            near.push((k + self.n[1], &self.walls[0][k]));
        }
        if i > 0 {
            near.push((k - self.n[1], &self.walls[0][k - self.n[1]]));
        }
        if j + 1 < self.n[1] {
            near.push((k + 1, &self.walls[1][k]));
        }
        if j > 0 {
            near.push((k - 1, &self.walls[1][k - 1]));
        }
        near.iter()
            .flat_map(|(c, w)| (self.first[*c]..self.first[*c + 1]).map(move |o| (o, *w)))
            .filter_map(|(o, w)| Some((o, self.level(s, o, w)?)))
            .collect()
    }

    /// Finds the way out of every span, from the spans that are open at their top.
    pub fn open_from(&mut self, open: &[usize]) {
        let mut heap = BinaryHeap::new();
        for &s in open {
            self.spans[s].out = self.spans[s].hi;
            // `Item` gives the smallest first, so the heights go in with their sign turned.
            heap.push(Item(-self.spans[s].out, s));
        }
        while let Some(Item(turned, s)) = heap.pop() {
            let out = -turned;
            if out < self.spans[s].out {
                continue;
            }
            for (o, level) in self.next(s) {
                let through = out.min(level);
                if through > self.spans[o].out {
                    self.spans[o].out = through;
                    heap.push(Item(-through, o));
                }
            }
        }
    }

    /// The top of a span on its column.
    pub fn top(&self, s: usize) -> V {
        let k = self.column[s];
        let (x, y) = (self.line(0, k / self.n[1]), self.line(1, k % self.n[1]));
        [x, y, self.spans[s].hi]
    }

    /// True when `s` is the middle of a block of columns of one room.
    pub fn amid(&self, s: usize, in_room: impl Fn(usize) -> bool) -> bool {
        let near = |s: usize| {
            let mut all = self.next(s);
            all.retain(|(o, _)| in_room(*o));
            all
        };
        let round = near(s);
        round.len() == 4 && round.iter().all(|(o, _)| near(*o).len() >= 3)
    }

    /// Where the next span of the same column starts: the top of the part above span `s`.
    pub fn above(&self, s: usize) -> f64 {
        match self.spans.get(s + 1) {
            Some(next) if self.column[s] == self.column[s + 1] => next.lo,
            _ => f64::NEG_INFINITY,
        }
    }

    /// The span under the point `p` of a roof: of the columns within one and a half steps, the
    /// highest span that ends at or below the point and starts below it.
    pub fn under(&self, p: V) -> Option<usize> {
        let r = 1.5 * self.step;
        let mut best: Option<usize> = None;
        for i in self.lines(0, p[0] - r, p[0] + r) {
            for j in self.lines(1, p[1] - r, p[1] + r) {
                let k = i * self.n[1] + j;
                for s in self.first[k]..self.first[k + 1] {
                    let hi = self.spans[s].hi;
                    if hi <= p[2] + SAME_MM && best.is_none_or(|b| hi > self.spans[b].hi) {
                        best = Some(s);
                    }
                }
            }
        }
        best
    }
}
