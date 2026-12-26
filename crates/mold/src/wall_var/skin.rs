//! MOLD-WALL-VAR (CamCraftLabs#1068): the skins of a part -- its faces, where faces that share an
//! edge and lie in one plane are one skin -- and the width of a skin through a point. How a CAD
//! system cuts a plane into faces, or how the part is turned, changes no answer of the rule.
//! Provenance: our own geometry; the tolerances are our own choices.

use super::land::{Loop, loops};
use super::{ALONG, PARALLEL};
use machinability::brep::Brep;
use machinability::geom::{Mesh, Tri, V, add, cross, dot, len, scale, sub, unit};
use std::collections::{BTreeMap, BTreeSet};

/// Two mesh vertices within this many mm are one point (our own choice: far below a sample).
pub(super) const SAME_POINT: f64 = 1e-4;
/// Two normals are the same direction when their dot product is at least this (our own choice:
/// about 0.003 degrees).
const SAME_WAY: f64 = 1.0 - 1e-9;
/// The width of a skin is the least of its chords through the point, over this many directions in
/// it (our own choice: 15 degrees apart). The first runs along the nearest edge of the skin, so
/// one is square to that edge: the width of a band is exact however the part is turned.
const WIDTH_DIRECTIONS: usize = 12;

/// The least chord of a skin through a point: its length, its direction, and its two ends along
/// that direction from the point.
pub(super) type Width = (f64, V, (f64, f64));

/// The skins of a part.
pub(super) struct Skins {
    /// The skin of each face: the lowest face id in it.
    of: BTreeMap<usize, usize>,
    /// The triangles of each skin, by their place in the mesh.
    tris: BTreeMap<usize, Vec<usize>>,
    /// The outline of each skin: the triangle edges that no other triangle of it shares.
    outline: BTreeMap<usize, Vec<(V, V)>>,
    /// The closed lines each outline falls into.
    loops: BTreeMap<usize, Vec<Loop>>,
    /// The skins that share an edge with each skin.
    beside: BTreeMap<usize, BTreeSet<usize>>,
    /// The skins with a triangle that is neither along the pull nor across it: a taper, or the
    /// rounding at an end of one. The mesh decides, not the samples: a rounding may be too small to
    /// have one that says so.
    sloped: BTreeSet<usize>,
}

/// A mesh vertex, in steps of SAME_POINT.
type Key = [i64; 3];

pub(super) fn key(v: V) -> Key {
    v.map(|x| (x / SAME_POINT).round() as i64)
}

/// The pairs of faces that share an edge: an edge of the B-rep, or two vertices of the mesh.
fn touching(brep: &Brep) -> BTreeSet<(usize, usize)> {
    let mut at: BTreeMap<[i64; 3], BTreeSet<usize>> = BTreeMap::new();
    for f in &brep.faces {
        for &v in &f.vertices {
            at.entry(key(v)).or_default().insert(f.id);
        }
    }
    let mut shared: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for faces in at.values() {
        for &a in faces {
            for &b in faces.range(a + 1..) {
                *shared.entry((a, b)).or_default() += 1;
            }
        }
    }
    let mut touch: BTreeSet<(usize, usize)> = shared
        .into_iter()
        .filter(|&(_, n)| n >= 2)
        .map(|(k, _)| k)
        .collect();
    for e in &brep.edges {
        for &a in &e.faces {
            for &b in e.faces.iter().filter(|&&b| b > a) {
                touch.insert((a, b));
            }
        }
    }
    touch
}

/// The normal of each flat face.
fn flat(mesh: &Mesh) -> BTreeMap<usize, V> {
    let mut normal: BTreeMap<usize, Option<V>> = BTreeMap::new();
    for t in &mesh.tris {
        let n = normal.entry(t.face).or_insert(Some(t.n));
        if n.is_some_and(|n| dot(n, t.n) < SAME_WAY) {
            *n = None;
        }
    }
    normal
        .into_iter()
        .filter_map(|(f, n)| n.map(|n| (f, n)))
        .collect()
}

impl Skins {
    pub(super) fn new(brep: &Brep, mesh: &Mesh, pull: V) -> Skins {
        let touch = touching(brep);
        let normal = flat(mesh);
        // Join the flat faces that share an edge and have one normal: they lie in one plane.
        let mut next: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
        for &(a, b) in &touch {
            if let (Some(&na), Some(&nb)) = (normal.get(&a), normal.get(&b))
                && dot(na, nb) >= SAME_WAY
            {
                next.entry(a).or_default().insert(b);
                next.entry(b).or_default().insert(a);
            }
        }
        let mut of: BTreeMap<usize, usize> = BTreeMap::new();
        let ids: BTreeSet<usize> = mesh.tris.iter().map(|t| t.face).collect();
        for &first in &ids {
            let mut todo = vec![first];
            while let Some(f) = todo.pop() {
                if let std::collections::btree_map::Entry::Vacant(e) = of.entry(f) {
                    e.insert(first);
                    todo.extend(next.get(&f).into_iter().flatten());
                }
            }
        }
        let mut skins = Skins {
            of,
            tris: BTreeMap::new(),
            outline: BTreeMap::new(),
            loops: BTreeMap::new(),
            beside: BTreeMap::new(),
            sloped: BTreeSet::new(),
        };
        for (a, b) in touch {
            let (a, b) = (skins.of(a), skins.of(b));
            if a != b {
                skins.beside.entry(a).or_default().insert(b);
                skins.beside.entry(b).or_default().insert(a);
            }
        }
        for (k, t) in mesh.tris.iter().enumerate() {
            let skin = skins.of(t.face);
            let lean = dot(t.n, pull).abs();
            if lean > ALONG && lean < -PARALLEL {
                skins.sloped.insert(skin);
            }
            skins.tris.entry(skin).or_default().push(k);
        }
        for (&skin, tris) in &skins.tris {
            let mut edges: BTreeMap<(Key, Key), (usize, V, V)> = BTreeMap::new();
            for t in tris.iter().filter_map(|&k| mesh.tris.get(k)) {
                for (u, v) in [(t.a, t.b), (t.b, t.c), (t.c, t.a)] {
                    let (ku, kv) = (key(u), key(v));
                    edges.entry((ku.min(kv), ku.max(kv))).or_insert((0, u, v)).0 += 1;
                }
            }
            let free = edges.into_values().filter(|e| e.0 == 1);
            let free: Vec<(V, V)> = free.map(|e| (e.1, e.2)).collect();
            skins.loops.insert(skin, loops(free.clone()));
            skins.outline.insert(skin, free);
        }
        skins
    }

    /// The skin that face `f` belongs to.
    pub(super) fn of(&self, f: usize) -> usize {
        self.of.get(&f).copied().unwrap_or(f)
    }

    /// The triangles of `skin`.
    pub(super) fn tris<'m>(&self, mesh: &'m Mesh, skin: usize) -> impl Iterator<Item = &'m Tri> {
        let of_it = self.tris.get(&skin).into_iter().flatten();
        of_it.filter_map(|&k| mesh.tris.get(k))
    }

    /// The closed lines of the outline of `skin`, the outer one first.
    pub(super) fn loops(&self, skin: usize) -> &[Loop] {
        self.loops.get(&skin).map_or(&[], Vec::as_slice)
    }

    /// The skins that share an edge with `skin`.
    pub(super) fn beside(&self, skin: usize) -> impl Iterator<Item = usize> + '_ {
        self.beside.get(&skin).into_iter().flatten().copied()
    }

    /// True when `skin` is a taper, or the rounding at an end of one.
    pub(super) fn is_sloped(&self, skin: usize) -> bool {
        self.sloped.contains(&skin)
    }

    /// The sloped skins reached from `first` over shared edges, without passing `across`: a taper
    /// with the roundings at its ends, or one of two slopes.
    pub(super) fn slope_run(&self, first: usize, across: usize) -> BTreeSet<usize> {
        let mut run = BTreeSet::new();
        let mut todo = vec![first];
        while let Some(at) = todo.pop() {
            for h in self.beside(at) {
                if h != first && h != across && self.is_sloped(h) && run.insert(h) {
                    todo.push(h);
                }
            }
        }
        run
    }

    /// The skins reached from `first` (outward normal `n`) over shared edges, without passing
    /// `across`, that lean against `n`: a taper that leads up to `first` with the roundings at its
    /// ends, whichever way the pull is.
    pub(super) fn leaning_run(
        &self,
        mesh: &Mesh,
        (first, n): (usize, V),
        across: usize,
    ) -> BTreeSet<usize> {
        let leans = |h: usize| {
            self.tris(mesh, h)
                .any(|t| dot(t.n, n) > ALONG && dot(t.n, n) < SAME_WAY)
        };
        let mut run = BTreeSet::new();
        let mut todo = vec![first];
        while let Some(at) = todo.pop() {
            for h in self.beside(at) {
                if h != first && h != across && !run.contains(&h) && leans(h) {
                    run.insert(h);
                    todo.push(h);
                }
            }
        }
        run
    }

    /// The way across the round skin `skin` at a point with the outward normal `n`, when the taper
    /// next to it (`leaning_run`) leans that way; None when it does not, or the skin is flat. The
    /// mesh cuts a round skin into flat strips, and the least chord (`width`) of a land higher than
    /// such a strip is wide is the width of the strip: the way across the land is along the line
    /// between two strips (CamCraftLabs#1194).
    pub(super) fn way_of_taper(
        &self,
        mesh: &Mesh,
        (skin, n): (usize, V),
        across: usize,
    ) -> Option<V> {
        let next = (self.tris(mesh, skin).map(|t| t.n))
            .filter(|&o| dot(o, n) < SAME_WAY)
            .max_by(|&o, &q| dot(o, n).total_cmp(&dot(q, n)))?;
        let line = cross(n, next);
        if len(line) < SAME_POINT {
            return None;
        }
        let line = unit(line);
        let run = self.leaning_run(mesh, (skin, n), across);
        let mut tapers = run.iter().flat_map(|&h| self.tris(mesh, h));
        let leans = tapers.any(|t| {
            let up = sub(t.n, scale(n, dot(t.n, n)));
            dot(t.n, n) > ALONG
                && dot(t.n, n) < SAME_WAY
                && dot(up, line).abs() >= -PARALLEL * len(up)
        });
        leans.then_some(line)
    }

    /// The direction in the plane square to `n` of the outline edge of `skin` nearest to `p`; None
    /// when the skin has no outline or that edge runs along `n`.
    fn along_the_edge(&self, skin: usize, p: V, n: V) -> Option<V> {
        let off = |&(u, v): &(V, V)| {
            let e = sub(v, u);
            let k = (dot(sub(p, u), e) / dot(e, e).max(1e-300)).clamp(0.0, 1.0);
            len(sub(p, add(u, scale(e, k))))
        };
        let (u, v) = self
            .outline
            .get(&skin)?
            .iter()
            .min_by(|a, b| off(a).total_cmp(&off(b)))?;
        let e = unit(sub(*v, *u));
        let flat = sub(e, scale(n, dot(e, n)));
        (len(flat) > 0.1).then(|| unit(flat))
    }

    /// The least width of `skin` through the point `p` (outward normal `n`): the shortest chord of
    /// the skin over `WIDTH_DIRECTIONS` directions square to `n`. A direction whose line leaves the
    /// skin at once (a curved face met across the grain) does not narrow it; None when no direction
    /// meets the skin.
    pub(super) fn width(&self, mesh: &Mesh, skin: usize, p: V, n: V) -> Option<Width> {
        self.width_over(mesh, skin, (p, n), |_, ends| ends)
    }

    /// The two chords of `skin` through the point `p` (outward normal `n`): along the nearest edge
    /// of the skin, and square to it. The least chord through the point can be cut short by the end
    /// of the part near the point -- a long narrow skin, the top of a rim along the part, ends with
    /// the part -- where these two are the ways across the band of the skin (CamCraftLabs#1322).
    /// None when the skin has no outline or that edge runs along `n`.
    pub(super) fn across_widths(
        &self,
        mesh: &Mesh,
        skin: usize,
        (p, n): (V, V),
    ) -> Option<[Width; 2]> {
        let e1 = self.along_the_edge(skin, p, n)?;
        let chord = |d| {
            let (lo, hi) = self.chord(mesh, skin, p, d)?;
            Some((hi - lo, d, (lo, hi)))
        };
        Some([chord(e1)?, chord(cross(n, e1))?])
    }

    /// The least width as `width` gives it, with the ends of each chord as `ends` changes them: it
    /// gets the direction and the two ends, and makes no chord shorter.
    pub(super) fn width_over(
        &self,
        mesh: &Mesh,
        skin: usize,
        (p, n): (V, V),
        ends: impl Fn(V, (f64, f64)) -> (f64, f64),
    ) -> Option<Width> {
        let e1 = self.along_the_edge(skin, p, n).unwrap_or_else(|| {
            let axis = if n[0].abs() < 0.9 {
                [1.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 0.0]
            };
            unit(cross(n, axis))
        });
        let e2 = cross(n, e1);
        let mut least: Option<Width> = None;
        for k in 0..WIDTH_DIRECTIONS {
            let a = (k as f64) * std::f64::consts::PI / WIDTH_DIRECTIONS as f64;
            let d = add(scale(e1, a.cos()), scale(e2, a.sin()));
            // `ends` makes no chord shorter: one no shorter than the least is not asked for.
            let shorter = |c: &(f64, f64)| least.is_none_or(|l: Width| c.1 - c.0 < l.0);
            let chord = self.chord(mesh, skin, p, d).filter(shorter);
            if let Some((lo, hi)) = chord.map(|c| ends(d, c)).filter(shorter) {
                least = Some((hi - lo, d, (lo, hi)));
            }
        }
        least
    }

    /// The ends along `d`, from `p`, of the part of the line through `p` along `d` that lies inside
    /// `skin`: the piece of the line the skin covers at `p`; None when the line leaves the skin's
    /// plane at once and the skin is met across the grain. The point may lie a little off the plane
    /// (the ray's hit point): each triangle is met in the plane through `p` parallel to it. A skin
    /// with a hole -- a rim ring -- has its far side in another piece of the line, and the hole
    /// keeps the two apart: the width of the ring at `p` is the piece at `p`, not the whole line.
    pub(super) fn chord(&self, mesh: &Mesh, skin: usize, p: V, d: V) -> Option<(f64, f64)> {
        let tol = 1e-6;
        // The pieces of the line inside the skin: one interval per triangle the line meets.
        let mut pieces: Vec<(f64, f64)> = Vec::new();
        for t in self
            .tris
            .get(&skin)?
            .iter()
            .filter_map(|&k| mesh.tris.get(k))
        {
            if dot(d, t.n).abs() > 1e-9 {
                continue;
            }
            let mut a = f64::NEG_INFINITY;
            let mut b = f64::INFINITY;
            let mut out = false;
            // Clip the line against the three edges: inside the triangle on the left of each edge.
            for (u, v) in [(t.a, t.b), (t.b, t.c), (t.c, t.a)] {
                let ln = cross(t.n, sub(v, u));
                let c = dot(sub(u, p), ln);
                let m = dot(d, ln);
                if m > 1e-9 {
                    a = a.max(c / m);
                } else if m < -1e-9 {
                    b = b.min(c / m);
                } else if c > tol {
                    // Parallel to this edge and on its outside: the line misses the triangle.
                    out = true;
                    break;
                }
            }
            if !out && a <= b {
                pieces.push((a, b));
            }
        }
        if pieces.is_empty() {
            return None;
        }
        // The piece at `p`: grow from it through the pieces it joins, the triangles tiling the skin.
        let (mut lo, mut hi) = (0.0, 0.0);
        let mut more = true;
        while more {
            more = false;
            for &(a, b) in &pieces {
                if a <= hi + tol && b >= lo - tol && (a < lo || b > hi) {
                    lo = lo.min(a);
                    hi = hi.max(b);
                    more = true;
                }
            }
        }
        Some((lo, hi.max(lo)))
    }
}
