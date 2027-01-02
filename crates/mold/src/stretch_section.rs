//! The cuts across the way out for the demolding stretch (stretch.rs, CamCraftLabs#961): the
//! outlines of one cut, joined to the separate pieces of the part that they bound, and the convex
//! hull of a piece. Provenance: our own geometry; the hull is Andrew's monotone chain, a textbook
//! method.

use machinability::geom::{V, cross, sub};
use std::collections::HashMap;
use std::f64::consts::TAU;

/// Just above and below a height where faces meet, mm.
pub(crate) const BESIDE_MM: f64 = 1e-3;
/// Heights closer together than this share of the part's length are cut once.
const FINEST: f64 = 1.0 / 2000.0;
/// The part is cut at least this many times along its length.
const CUTS: f64 = 200.0;
/// Ends of outline sides closer together than about this are one point, mm.
const WELD_MM: f64 = 1e-3;
/// Two outlines closer together than this touch, mm.
const TOUCH_MM: f64 = 1e-2;

pub(crate) type P = [f64; 2];

/// One side of an outline: its ends, its outward direction and the triangle it was cut from.
#[derive(Clone, Copy)]
pub(crate) struct Side {
    a: P,
    b: P,
    n: P,
    pub tri: usize,
}

impl Side {
    /// A point `by` out from the middle of the side; below 0 it lies in the material.
    fn beside(&self, by: f64) -> P {
        let at = |k: usize| (self.a[k] + self.b[k]) / 2.0 + by * self.n[k];
        [at(0), at(1)]
    }

    fn crosses(&self, o: &Side) -> bool {
        let across = |s: &Side, p: P, q: P| turn(s.a, s.b, p) * turn(s.a, s.b, q) < 0.0;
        across(self, o.a, o.b) && across(o, self.a, self.b)
    }

    fn distance(&self, p: P) -> f64 {
        let d = [self.b[0] - self.a[0], self.b[1] - self.a[1]];
        let to = [p[0] - self.a[0], p[1] - self.a[1]];
        let along = (to[0] * d[0] + to[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-300);
        let k = along.clamp(0.0, 1.0);
        (to[0] - k * d[0]).hypot(to[1] - k * d[1])
    }
}

/// One connected piece of a cut: its outlines (the outer one and those of its holes) and its hull.
pub(crate) struct Piece {
    pub outlines: Vec<Vec<Side>>,
    lo: P,
    hi: P,
    pub hull: Vec<P>,
}

/// Which way `p` lies from the line through `a` and `b`: above 0 is to the left.
pub(crate) fn turn(a: P, b: P, p: P) -> f64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

/// One side of the convex hull of sorted points, without its last point.
fn half(points: impl Iterator<Item = P>) -> Vec<P> {
    let mut out: Vec<P> = Vec::new();
    for q in points {
        while let [.., o, a] = out.as_slice() {
            if turn(*o, *a, q) > 0.0 {
                break;
            }
            out.pop();
        }
        out.push(q);
    }
    out.pop();
    out
}

/// The convex hull (Andrew's monotone chain), anticlockwise.
pub(crate) fn hull(mut p: Vec<P>) -> Vec<P> {
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    p.dedup();
    let mut out = half(p.iter().copied());
    out.extend(half(p.iter().rev().copied()));
    out
}

/// The length of a closed ring of points.
pub(crate) fn around(p: &[P]) -> f64 {
    let next = p.iter().cycle().skip(1);
    p.iter()
        .zip(next)
        .map(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]))
        .sum()
}

/// How far a point must go along `way` to leave the ring (a hull, anticlockwise): 0 outside it.
pub(crate) fn way_out(ring: &[P], p: P, way: P) -> f64 {
    let mut far = f64::MAX;
    for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        let (d, l) = ([b[0] - a[0], b[1] - a[1]], (b[0] - a[0]).hypot(b[1] - a[1]));
        let out = [d[1] / l, -d[0] / l];
        let inside = (a[0] - p[0]) * out[0] + (a[1] - p[1]) * out[1];
        if inside <= 0.0 {
            return 0.0;
        }
        let speed = way[0] * out[0] + way[1] * out[1];
        if speed > 1e-12 {
            far = far.min(inside / speed);
        }
    }
    far
}

/// How far inside the ring (a hull, anticlockwise) `p` lies: below 0 outside it.
pub(crate) fn inside(ring: &[P], p: P) -> f64 {
    let next = ring.iter().cycle().skip(1);
    let off = |(a, b): (&P, &P)| turn(*a, *b, p) / (b[0] - a[0]).hypot(b[1] - a[1]);
    ring.iter().zip(next).map(off).fold(f64::MAX, f64::min)
}

/// Directions round the part in which the depth is measured.
pub(crate) const WAYS: usize = 180;

pub(crate) fn ways() -> Vec<P> {
    let way = |i: usize| (TAU * i as f64 / WAYS as f64).sin_cos();
    (0..WAYS).map(way).map(|(s, c)| [c, s]).collect()
}

/// How far the points reach each way.
pub(crate) fn reach(points: &[P], ways: &[P]) -> Vec<f64> {
    let far = |w: &P| {
        let along = points.iter().map(|p| p[0] * w[0] + p[1] * w[1]);
        along.fold(f64::MIN, f64::max)
    };
    ways.iter().map(far).collect()
}

/// Sets that are joined two at a time.
pub(crate) struct Sets(Vec<usize>);

impl Sets {
    pub fn new(n: usize) -> Sets {
        Sets((0..n).collect())
    }

    pub fn root(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }

    pub fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.root(a), self.root(b));
        self.0[a.max(b)] = a.min(b);
    }

    /// The members of each set, sets and members in rising order.
    pub fn groups(&mut self) -> Vec<Vec<usize>> {
        let mut of: Vec<Vec<usize>> = vec![Vec::new(); self.0.len()];
        for i in 0..self.0.len() {
            let r = self.root(i);
            of[r].push(i);
        }
        of.retain(|g| !g.is_empty());
        of
    }
}

impl Piece {
    fn new(outlines: Vec<Vec<Side>>) -> Piece {
        let ends = || outlines.iter().flatten().flat_map(|s| [s.a, s.b]);
        let far = |k: usize, start: f64, pick: fn(f64, f64) -> f64| {
            ends().map(|p| p[k]).fold(start, pick)
        };
        let lo = [far(0, f64::MAX, f64::min), far(1, f64::MAX, f64::min)];
        let hi = [far(0, f64::MIN, f64::max), far(1, f64::MIN, f64::max)];
        let hull = hull(ends().collect());
        Piece {
            outlines,
            lo,
            hi,
            hull,
        }
    }

    /// True inside any of the outlines: a hole of the piece counts as inside.
    pub fn holds(&self, p: P) -> bool {
        let inside = |sides: &Vec<Side>| {
            let over = sides.iter().filter(|s| {
                (s.a[1] > p[1]) != (s.b[1] > p[1])
                    && p[0] < s.a[0] + (p[1] - s.a[1]) / (s.b[1] - s.a[1]) * (s.b[0] - s.a[0])
            });
            over.count() % 2 == 1
        };
        (0..2).all(|k| p[k] >= self.lo[k] && p[k] <= self.hi[k]) && self.outlines.iter().any(inside)
    }

    /// True when the two pieces lie over one another or side by side with no gap, or one lies in a
    /// hole of the other.
    pub fn meets(&self, o: &Piece) -> bool {
        if (0..2).any(|k| self.lo[k] > o.hi[k] + TOUCH_MM || o.lo[k] > self.hi[k] + TOUCH_MM) {
            return false;
        }
        let inside =
            |s: &Side, o: &Piece| [-TOUCH_MM, TOUCH_MM].iter().any(|t| o.holds(s.beside(*t)));
        let sides = || self.outlines.iter().flatten();
        let others = || o.outlines.iter().flatten();
        // One point of each tells most pairs, then all points.
        if sides().take(1).any(|s| inside(s, o)) || others().take(1).any(|s| inside(s, self)) {
            return true;
        }
        if sides().any(|s| inside(s, o)) || others().any(|s| inside(s, self)) {
            return true;
        }
        let near = |s: &&Side, o: &Piece| {
            let apart = |k: usize| s.a[k].max(s.b[k]) < o.lo[k] || s.a[k].min(s.b[k]) > o.hi[k];
            !(0..2).any(apart)
        };
        let close: Vec<&Side> = others().filter(|s| near(s, self)).collect();
        let mut own = sides().filter(|s| near(s, o));
        own.any(|s| close.iter().any(|t| s.crosses(t)))
    }

    /// How far `p` lies from the piece: 0 inside its outlines.
    pub fn distance(&self, p: P) -> f64 {
        if self.holds(p) {
            return 0.0;
        }
        let sides = self.outlines.iter().flatten();
        sides.map(|s| s.distance(p)).fold(f64::MAX, f64::min)
    }
}

/// Joins the sides that share an end to outlines. Ends that meet no other (a gap in the mesh) are
/// joined to the nearest such end, so that a gap does not part an outline.
fn outlines(sides: &[Side]) -> Vec<Vec<Side>> {
    let mut sets = Sets::new(sides.len());
    let mut met = vec![[false; 2]; sides.len()];
    // Four grids, each moved by half a cell: two ends close together share a cell of one of them.
    for (dx, dy) in [(0.0, 0.0), (0.5, 0.0), (0.0, 0.5), (0.5, 0.5)] {
        let mut cells: HashMap<(i64, i64), (usize, usize)> = HashMap::new();
        for (i, s) in sides.iter().enumerate() {
            for (e, p) in [s.a, s.b].into_iter().enumerate() {
                let cell = |x: f64, d: f64| (x / WELD_MM + d).floor() as i64;
                let first = *cells
                    .entry((cell(p[0], dx), cell(p[1], dy)))
                    .or_insert((i, e));
                if first != (i, e) {
                    sets.join(first.0, i);
                    met[i][e] = true;
                    met[first.0][first.1] = true;
                }
            }
        }
    }
    let end = |(i, e): (usize, usize)| [sides[i].a, sides[i].b][e];
    let all = (0..sides.len()).flat_map(|i| [(i, 0), (i, 1)]);
    let loose: Vec<(usize, usize)> = all.filter(|&(i, e)| !met[i][e]).collect();
    for &one in &loose {
        let p = end(one);
        let away = |q: P| (p[0] - q[0]).hypot(p[1] - q[1]);
        let others = loose.iter().filter(|o| **o != one);
        if let Some(near) = others.min_by(|a, b| away(end(**a)).total_cmp(&away(end(**b)))) {
            sets.join(one.0, near.0);
        }
    }
    let of = |g: Vec<usize>| g.into_iter().map(|i| sides[i]).collect();
    sets.groups().into_iter().map(of).collect()
}

/// Each outline where the plane at height `h` cuts the triangles (in the frame of the way out; `at`
/// are the ones to look at), as a piece of its own.
pub(crate) fn rings(tris: &[[V; 3]], at: &[usize], h: f64) -> Vec<Piece> {
    let mut sides = Vec::new();
    for &i in at {
        let tri = &tris[i];
        let mut ends = Vec::with_capacity(2);
        for (a, b) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
            if (a[2] < h) != (b[2] < h) {
                let k = (h - a[2]) / (b[2] - a[2]);
                ends.push([a[0] + k * (b[0] - a[0]), a[1] + k * (b[1] - a[1])]);
            }
        }
        if let [a, b] = ends[..] {
            let n = cross(sub(tri[1], tri[0]), sub(tri[2], tri[0]));
            let l = n[0].hypot(n[1]).max(1e-300);
            sides.push(Side {
                a,
                b,
                n: [n[0] / l, n[1] / l],
                tri: i,
            });
        }
    }
    outlines(&sides)
        .into_iter()
        .map(|o| Piece::new(vec![o]))
        .collect()
}

/// The separate pieces of the part where the plane at height `h` cuts the triangles (in the frame
/// of the way out; `at` are the ones to look at). What lies in a hole of a piece belongs to that piece: a loop round the outside
/// goes round both.
pub(crate) fn cut(tris: &[[V; 3]], at: &[usize], h: f64) -> Vec<Piece> {
    let mut rings = rings(tris, at, h);
    let mut sets = Sets::new(rings.len());
    for i in 0..rings.len() {
        for j in 0..i {
            if sets.root(i) != sets.root(j) && rings[i].meets(&rings[j]) {
                sets.join(i, j);
            }
        }
    }
    let mut out = Vec::new();
    for g in sets.groups() {
        let own = g
            .iter()
            .flat_map(|&i| std::mem::take(&mut rings[i].outlines));
        let piece = Piece::new(own.collect());
        if piece.hull.len() >= 3 {
            out.push(piece);
        }
    }
    out
}

/// The heights to cut at: beside every height of a vertex, and between them.
pub(crate) fn heights(tris: &[[V; 3]]) -> Vec<f64> {
    let mut z: Vec<f64> = tris.iter().flatten().map(|p| p[2]).collect();
    z.sort_by(f64::total_cmp);
    let (Some(&lo), Some(&hi)) = (z.first(), z.last()) else {
        return Vec::new();
    };
    let finest = ((hi - lo) * FINEST).max(4.0 * BESIDE_MM);
    let mut level = vec![lo];
    let mut last = lo;
    for h in z {
        if h - last >= finest {
            level.push(h);
            last = h;
        }
    }
    // The last height is the lip of the opening: it is always cut.
    if hi - last > 4.0 * BESIDE_MM {
        level.push(hi);
    } else if let Some(end) = level.last_mut().filter(|_| hi > last && last > lo) {
        *end = hi;
    }
    let mut out = Vec::new();
    for w in level.windows(2) {
        let (a, b) = (w[0] + BESIDE_MM, w[1] - BESIDE_MM);
        let n = ((b - a) * CUTS / (hi - lo)).ceil().max(2.0) as usize;
        out.extend((0..=n).map(|i| a + (b - a) * i as f64 / n as f64));
    }
    out
}
