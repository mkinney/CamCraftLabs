//! The space that a liquid fills, as columns (CamCraftLabs#961): vertical lines on a square grid,
//! each cut by the part's mesh into spans of liquid, and for each span the height at which its air
//! can still get out. Heights are exact on the lines; only the grid's step limits the areas.
//! Provenance: our own geometry. The way out is the widest-path form of Dijkstra's algorithm
//! (published 1959): the path to the open whose lowest passage is the highest.

use crate::air_mesh::{WELD_MM, crossing, left, snap};
use crate::voxels::Item;
use machinability::brep::Brep;
use machinability::geom::{Mesh, Tri, V, len, sub};
use std::collections::{BinaryHeap, HashMap};
use std::ops::Range;

/// Grid steps along the longer side of the part, seen along the pour.
const STEPS: f64 = 200.0;
/// The grid is no finer than this, mm.
const LEAST_STEP_MM: f64 = 0.05;
/// Two heights closer than this are one, mm.
const SAME_MM: f64 = 1e-7;
/// A column counts as this far off its line for a crown, along X and Y, mm.
pub(crate) const ASIDE_MM: [f64; 2] = [1e-6, 1e-8];
/// More than this share of columns that the mesh does not close: the mesh has holes.
const BAD_SHARE: f64 = 0.005;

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

/// Where a column stands, and its spans.
pub(crate) type Place = ([f64; 2], Range<usize>);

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
    /// More spans that each span meets, past its four neighbours: see `link`.
    links: Vec<Vec<(usize, f64)>>,
}

impl Columns {
    /// The columns of a part whose pour rises along +Z, from a mesh of `air_mesh::join`. None when
    /// the mesh is not closed.
    pub fn new(mesh: &Mesh, side: Side) -> Option<Columns> {
        let size = [mesh.hi[0] - mesh.lo[0], mesh.hi[1] - mesh.lo[1]];
        let step = snap((size[0].max(size[1]) / STEPS).max(LEAST_STEP_MM));
        let n = size.map(|s| (s / step).ceil() as usize + 3);
        // One column of free space on each side. The odd shift keeps most lines off the mesh's
        // edges; `crossing` decides for the others.
        let at = [
            snap(mesh.lo[0] - step * 0.990_731),
            snap(mesh.lo[1] - step * 0.989_457),
        ];
        let mut c = Columns {
            step,
            n,
            at,
            spans: Vec::new(),
            first: Vec::new(),
            column: Vec::new(),
            walls: [vec![Vec::new(); n[0] * n[1]], vec![Vec::new(); n[0] * n[1]]],
            links: Vec::new(),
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
        c.links = vec![Vec::new(); c.spans.len()];
        (bad as f64 <= BAD_SHARE * hits.len() as f64).then_some(c)
    }

    fn line(&self, axis: usize, i: usize) -> f64 {
        self.at[axis] + i as f64 * self.step
    }

    /// The first grid line of `axis` at `x` or past it. The lines and the mesh are on one lattice,
    /// so the comparison is exact.
    fn first_line(&self, axis: usize, x: f64) -> usize {
        let mut i = ((x - self.at[axis]) / self.step).ceil().max(0.0) as usize;
        while i > 0 && self.line(axis, i - 1) >= x {
            i -= 1;
        }
        while self.line(axis, i) < x {
            i += 1;
        }
        i
    }

    /// The grid lines of `axis` from `a` to before `b`.
    fn lines(&self, axis: usize, a: f64, b: f64) -> Range<usize> {
        self.first_line(axis, a)..self.first_line(axis, b).min(self.n[axis])
    }

    /// Adds the points where the columns cross the triangle: height, face, and whether the
    /// column leaves the part there.
    fn cross(&self, t: &Tri, hits: &mut [Vec<(f64, usize, bool)>]) {
        let ends = |k: usize| {
            let v = [t.a[k], t.b[k], t.c[k]];
            (
                v.iter().copied().fold(f64::MAX, f64::min),
                v.iter().copied().fold(f64::MIN, f64::max),
            )
        };
        let (x, y) = (ends(0), ends(1));
        for i in self.lines(0, x.0, x.1) {
            for j in self.lines(1, y.0, y.1) {
                if let Some((z, leaves)) = crossing(t, [self.line(0, i), self.line(1, j)]) {
                    hits[i * self.n[1] + j].push((z, t.face, leaves));
                }
            }
        }
    }

    /// The last column before the point where the edge from `a` to `b` crosses line `j` of the
    /// other axis, near `x` along `axis`. It agrees with `cross` on every tie.
    fn slot(&self, axis: usize, j: usize, (a, b): (V, V), x: f64) -> usize {
        // The way up the other axis has the smaller X on its left, but the smaller Y on its right.
        let (a, b) = if a[1 - axis] < b[1 - axis] {
            (a, b)
        } else {
            (b, a)
        };
        let before = |i: usize| {
            let mut p = [self.line(axis, i), self.line(1 - axis, j)];
            if axis == 1 {
                p.swap(0, 1);
            }
            left(a, b, p) == (axis == 0)
        };
        let last = self.n[axis] - 1;
        let mut i = (((x - self.at[axis]) / self.step).max(0.0) as usize).min(last);
        while i > 0 && !before(i) {
            i -= 1;
        }
        while i < last && before(i + 1) {
            i += 1;
        }
        i
    }

    /// Adds the triangle's cut with each vertical plane of the grid that runs along `axis`, as
    /// height ranges between neighbouring columns.
    fn section(&mut self, t: &Tri, axis: usize) {
        let (across, p) = (1 - axis, [t.a, t.b, t.c]);
        let low = p.iter().map(|q| q[across]).fold(f64::MAX, f64::min);
        let high = p.iter().map(|q| q[across]).fold(f64::MIN, f64::max);
        for j in self.lines(across, low, high) {
            let y = self.line(across, j);
            let mut ends: Vec<([f64; 2], usize)> = Vec::with_capacity(2);
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                let (a, b) = (p[a], p[b]);
                if (a[across] <= y) != (b[across] <= y) {
                    let k = (y - a[across]) / (b[across] - a[across]);
                    let x = a[axis] + k * (b[axis] - a[axis]);
                    let slot = self.slot(axis, j, (a, b), x);
                    ends.push(([x, a[2] + k * (b[2] - a[2])], slot));
                }
            }
            let [(mut s, from), (mut e, to)] = ends[..] else {
                continue;
            };
            if s[0] > e[0] {
                (s, e) = (e, s);
            }
            let steep = from == to || s[0] == e[0];
            let height =
                |x: f64| s[1] + (e[1] - s[1]) * ((x - s[0]) / (e[0] - s[0])).clamp(0.0, 1.0);
            for i in from.min(to)..=from.max(to) {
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
    pub fn level(a: &Span, b: &Span, walls: &[(f64, f64)]) -> Option<f64> {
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

    /// Joins two spans that meet at `level` though their columns are no neighbours.
    pub fn link(&mut self, a: usize, b: usize, level: f64) {
        self.links[a].push((b, level));
        self.links[b].push((a, level));
    }

    /// The spans that meet span `s`, each with the level at which they do.
    pub fn next(&self, s: usize) -> Vec<(usize, f64)> {
        let mut all = self.beside(s);
        all.extend(&self.links[s]);
        all
    }

    /// Those of them in the four neighbouring columns.
    pub fn beside(&self, s: usize) -> Vec<(usize, f64)> {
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
            .filter_map(|(o, w)| Some((o, Self::level(&self.spans[s], &self.spans[o], w)?)))
            .collect()
    }

    /// Finds the way out of every span, from the spans that meet the open, each with the height
    /// down to which it does.
    pub fn open_from(&mut self, open: &[(usize, f64)]) {
        let mut heap = BinaryHeap::new();
        for &(s, level) in open {
            if level > self.spans[s].out {
                self.spans[s].out = level;
                // `Item` gives the smallest first, so the heights go in with their sign turned.
                heap.push(Item(-level, s));
            }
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
            let mut all = self.beside(s);
            all.retain(|(o, _)| in_room(*o));
            all
        };
        let round = near(s);
        round.len() == 4 && round.iter().all(|(o, _)| near(*o).len() >= 3)
    }

    /// The two columns across the corners of the grid square, one step on along X: the place of the
    /// column of `s`, moved as in `columns_near`, then the place and the spans of each.
    pub fn corners(&self, s: usize) -> ([f64; 2], Vec<Place>) {
        let k = self.column[s];
        let (i, j) = (k / self.n[1], k % self.n[1]);
        let at = |i, j| [self.line(0, i) + ASIDE_MM[0], self.line(1, j) + ASIDE_MM[1]];
        let mut far = Vec::with_capacity(2);
        for j in [j.checked_sub(1), Some(j + 1)].into_iter().flatten() {
            if i + 1 < self.n[0] && j < self.n[1] {
                let k = (i + 1) * self.n[1] + j;
                far.push((at(i + 1, j), self.first[k]..self.first[k + 1]));
            }
        }
        (at(i, j), far)
    }

    /// The columns within `r` of the point along X and along Y: where each one stands, and its
    /// spans. The place is moved a little to the side that `air_mesh::left` takes on a tie.
    pub fn columns_near(&self, p: V, r: f64) -> Vec<Place> {
        let mut near = Vec::new();
        for i in self.lines(0, p[0] - r, p[0] + r) {
            for j in self.lines(1, p[1] - r, p[1] + r) {
                let k = i * self.n[1] + j;
                let at = [self.line(0, i) + ASIDE_MM[0], self.line(1, j) + ASIDE_MM[1]];
                near.push((at, self.first[k]..self.first[k + 1]));
            }
        }
        near
    }
}
