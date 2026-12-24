//! MOLD-WALL-VAR (CamCraftLabs#1100): how wide a skin is where its least chord through a point says
//! too little: a land that goes on past a small bevel, and a wide face with a small hole in it.
//! Provenance: our own geometry; the shares and tolerances are our own choices.

use super::skin::{SAME_POINT, Skins, key};
use super::{PARALLEL, SAME_LENGTH};
use machinability::geom::{Mesh, Tri, V, add, cross, dot, len, scale, sub};
use std::collections::BTreeSet;

/// Two ends of a line over the mesh within this many mm meet (as in `Skins::chord`).
const MEET: f64 = 1e-6;
/// A hole at most this share of the nominal wall across does not divide the face it is in: the face
/// round it is one wide face, not two bands.
const SMALL_HOLE: f64 = 0.25;

/// One closed line of the outline of a skin: the outer one, or the edge of a hole.
pub(super) struct Loop {
    edges: Vec<(V, V)>,
    /// Twice the distance from its middle to its farthest point: the diameter of a round hole.
    across: f64,
}

/// The closed lines that the outline `edges` of a skin falls into, the widest first.
pub(super) fn loops(edges: Vec<(V, V)>) -> Vec<Loop> {
    let mut left = edges;
    let mut found = Vec::new();
    while let Some(first) = left.pop() {
        let mut ends = BTreeSet::from([key(first.0), key(first.1)]);
        let mut edges = vec![first];
        loop {
            let (on, off): (Vec<_>, Vec<_>) = left
                .into_iter()
                .partition(|e| ends.contains(&key(e.0)) || ends.contains(&key(e.1)));
            left = off;
            if on.is_empty() {
                break;
            }
            ends.extend(on.iter().flat_map(|e| [key(e.0), key(e.1)]));
            edges.extend(on);
        }
        let sum = ends
            .iter()
            .fold([0.0; 3], |s, k| add(s, k.map(|x| x as f64)));
        let mid = scale(sum, SAME_POINT / ends.len() as f64);
        let far = edges
            .iter()
            .map(|e| len(sub(e.0, mid)).max(len(sub(e.1, mid))));
        let across = 2.0 * far.fold(0.0, f64::max);
        found.push(Loop { edges, across });
    }
    found.sort_by(|a, b| b.across.total_cmp(&a.across));
    found
}

/// A piece of a line: its two ends along the line, and the height over the start of the line at each.
type Piece = ((f64, f64), (f64, f64));

/// The land round a point of a skin: the skin, its small holes filled, and the faces it goes on over.
pub(super) struct Land<'a> {
    p: V,
    n: V,
    /// The land is at most this much higher or lower than `p`.
    rise: f64,
    tris: Vec<&'a Tri>,
    holes: Vec<&'a Loop>,
}

impl<'a> Land<'a> {
    /// The land of `skin` round `p` (outward normal `n`) for the nominal wall `nominal`: with the
    /// faces reached over shared edges whose triangles are within about 14 degrees of `n`
    /// (`PARALLEL`) and at most `rise` higher or lower. A steeper bevel ends the land: the lip in
    /// front of it is no wall (`a_bevel_and_a_flat_do_not_make_a_lip_a_wall`).
    pub(super) fn new(
        skins: &'a Skins,
        mesh: &'a Mesh,
        skin: usize,
        (p, n): (V, V),
        (rise, nominal): (f64, f64),
    ) -> Land<'a> {
        let level = |h: usize| skins.tris(mesh, h).filter(|t| dot(t.n, n) >= -PARALLEL);
        let mut tris: Vec<&Tri> = level(skin).collect();
        let mut seen = BTreeSet::from([skin]);
        let mut todo = vec![skin];
        while let Some(at) = todo.pop() {
            for h in skins.beside(at) {
                if seen.insert(h) {
                    let before = tris.len();
                    tris.extend(level(h));
                    if tris.len() > before {
                        todo.push(h);
                    }
                }
            }
        }
        // The first line is the outer one.
        let holes = skins.loops(skin).iter().skip(1);
        Land {
            p,
            n,
            rise,
            tris,
            holes: holes.filter(|l| l.across <= SMALL_HOLE * nominal).collect(),
        }
    }

    /// The piece of the line along `d` that lies over the triangle `t`, seen along the normal.
    fn over(&self, t: &Tri, d: V) -> Option<Piece> {
        let (mut a, mut b) = (f64::NEG_INFINITY, f64::INFINITY);
        // Keep the part of the line where c - m x <= 0.
        let mut keep = |c: f64, m: f64| {
            if m > 1e-9 {
                a = a.max(c / m);
            } else if m < -1e-9 {
                b = b.min(c / m);
            } else if c > MEET {
                b = f64::NEG_INFINITY;
            }
        };
        for (u, v) in [(t.a, t.b), (t.b, t.c), (t.c, t.a)] {
            let left = cross(self.n, sub(v, u));
            keep(dot(sub(u, self.p), left), dot(d, left));
        }
        // The height at x is h - s x.
        let up = dot(self.n, t.n);
        let (h, s) = (dot(sub(t.a, self.p), t.n) / up, dot(d, t.n) / up);
        keep(h - self.rise, s);
        keep(-h - self.rise, -s);
        (a < b).then_some(((a, b), (h - s * a, h - s * b)))
    }

    /// The piece of the line along `d` that crosses a hole.
    fn through(&self, hole: &Loop, d: V) -> Option<Piece> {
        let side = cross(self.n, d);
        let (mut a, mut b) = (f64::INFINITY, f64::NEG_INFINITY);
        for &(u, v) in &hole.edges {
            let (u, v) = (sub(u, self.p), sub(v, self.p));
            let (su, sv) = (dot(u, side), dot(v, side));
            if (su > 0.0) != (sv > 0.0) {
                let x = dot(u, d) + (dot(v, d) - dot(u, d)) * su / (su - sv);
                (a, b) = (a.min(x), b.max(x));
            }
        }
        (a < b).then_some(((a, b), (0.0, 0.0)))
    }

    /// The ends of the chord `lo..hi` of the skin along `d` where it goes on over the land without a
    /// step.
    pub(super) fn go_on(&self, d: V, (lo, hi): (f64, f64)) -> (f64, f64) {
        (-self.end(scale(d, -1.0), -lo), self.end(d, hi))
    }

    fn end(&self, d: V, from: f64) -> f64 {
        let tris = self.tris.iter().filter_map(|t| self.over(t, d));
        let holes = self.holes.iter().filter_map(|h| self.through(h, d));
        let pieces: Vec<Piece> = tris.chain(holes).collect();
        let (mut at, mut height) = (from, 0.0);
        while let Some(&((_, b), (_, h))) = pieces.iter().find(|((a, b), (ha, hb))| {
            let here = ha + (hb - ha) * (at - a) / (b - a);
            *a <= at + MEET && *b > at + MEET && (here - height).abs() <= SAME_LENGTH
        }) {
            (at, height) = (b, h);
        }
        at
    }
}
