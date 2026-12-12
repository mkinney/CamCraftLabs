//! Finds the cylinder faces of a triangle solid: from two flat strips that bend into each other,
//! the axis is the line they bend round and the circle goes through their three rims; the face is
//! every connected triangle whose corners lie on that circle and whose normal points to the axis
//! or away from it. Three strips at least, so a single bend between two walls is never a cylinder.
//! Provenance: our own geometry.

use crate::segment::{Flats, STEP_DEG, bends};
use crate::stl::Solid;
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};
use std::collections::BTreeSet;

/// The two strips of a start differ in width by at most this factor (a circle is cut in equal
/// steps; a wall beside the first strip of a rounding is much wider).
const EVEN: f64 = 1.6;
/// How far a corner may lie from the circle, as a share of the radius.
const ON_CIRCLE: f64 = 1e-3;
/// The fewest strips of a round face.
const STRIPS: usize = 3;

pub struct Round {
    pub tris: Vec<usize>,
    pub axis: V,
    pub origin: V,
    pub radius: f64,
    pub concave: bool,
}

/// A circle square to `a`, in the plane coordinates (u, w).
struct Circle {
    a: V,
    u: V,
    w: V,
    c: (f64, f64),
    r: f64,
}

impl Circle {
    fn flat(&self, p: V) -> (f64, f64) {
        (dot(p, self.u), dot(p, self.w))
    }

    /// From the axis to `p`, square to the axis.
    fn radial(&self, p: V) -> V {
        let (x, y) = self.flat(p);
        add(scale(self.u, x - self.c.0), scale(self.w, y - self.c.1))
    }
}

pub fn find(s: &Solid, flats: &Flats) -> Vec<Round> {
    let mut taken = vec![false; s.t.len()];
    let mut tried: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut out = Vec::new();
    for t in 0..s.t.len() {
        for k in 0..3 {
            let u = s.across[t][k];
            let (f, g) = (flats.of[t], flats.of[u]);
            if f == g
                || taken[t]
                || taken[u]
                || !bends(flats.n[f], flats.n[g])
                || !tried.insert((f.min(g), f.max(g)))
            {
                continue;
            }
            let Some(c) = start(s, flats, (f, g), s.v[s.t[t][k]]) else {
                continue;
            };
            if let Some(r) = grow(s, flats, c, t, &taken) {
                for &x in &r.tris {
                    taken[x] = true;
                }
                out.push(r);
            }
        }
    }
    out
}

/// The circle of two strips that meet at `rim`.
fn start(s: &Solid, flats: &Flats, (f, g): (usize, usize), rim: V) -> Option<Circle> {
    let mut a = unit(cross(flats.n[f], flats.n[g]));
    if len(a) < 0.5 {
        return None;
    }
    // An axis within single precision of X, Y or Z is that axis.
    for k in 0..3 {
        if a[k].abs() > 1.0 - 1e-8 {
            a = [0.0; 3];
            a[k] = 1.0;
        }
    }
    let u = unit(sub(flats.n[f], scale(a, dot(flats.n[f], a))));
    let mut c = Circle {
        a,
        u,
        w: cross(a, u),
        c: (0.0, 0.0),
        r: 0.0,
    };
    // The far rim of each strip, seen along the axis.
    let o = c.flat(rim);
    let far = |f: usize| {
        flats.tris[f]
            .iter()
            .flat_map(|&t| s.t[t])
            .map(|i| c.flat(s.v[i]))
            .map(|p| (p.0 - o.0, p.1 - o.1))
            .max_by(|p, q| p.0.hypot(p.1).total_cmp(&q.0.hypot(q.1)))
    };
    let (p, q) = (far(f)?, far(g)?);
    let (lp, lq) = (p.0.hypot(p.1), q.0.hypot(q.1));
    if lp.min(lq) < 10.0 * s.weld || lp.max(lq) > EVEN * lp.min(lq) {
        return None;
    }
    // The circle through the rim and the two far points.
    let d = 2.0 * (p.0 * q.1 - p.1 * q.0);
    if d.abs() < 1e-12 {
        return None;
    }
    let x = (q.1 * lp * lp - p.1 * lq * lq) / d;
    let y = (p.0 * lq * lq - q.0 * lp * lp) / d;
    c.c = (o.0 + x, o.1 + y);
    c.r = x.hypot(y);
    (c.r.is_finite() && c.r > 10.0 * s.weld).then_some(c)
}

/// Every connected triangle on the circle, from `seed`; None when they are too few strips.
fn grow(s: &Solid, flats: &Flats, c: Circle, seed: usize, taken: &[bool]) -> Option<Round> {
    let tol = (ON_CIRCLE * c.r).max(4.0 * s.weld);
    let side = |t: usize| -> f64 {
        let m = s.t[t].iter().fold([0.0; 3], |m, &i| add(m, s.v[i]));
        dot(s.n[t], unit(c.radial(scale(m, 1.0 / 3.0))))
    };
    let out = side(seed).signum();
    let chord = 2.0 * c.r * (STEP_DEG / 2.0).to_radians().sin() + tol;
    let on = |t: usize| {
        let p = s.t[t].map(|i| s.v[i]);
        let r = p.map(|x| c.radial(x));
        // Corners on the circle, no side across more than one step of it, and the normal along
        // the radius (a lid has its corners on the circle too, but faces along the axis).
        r.iter().all(|x| (len(*x) - c.r).abs() <= tol)
            && (0..3).all(|k| len(sub(r[(k + 1) % 3], r[k])) <= chord)
            && (side(t) * out > 0.9 || s.area[t] <= tol * c.r)
            && dot(s.n[t], c.a).abs() < 0.3
    };
    if !on(seed) {
        return None;
    }
    let mut seen = BTreeSet::from([seed]);
    let mut tris = vec![seed];
    let mut i = 0;
    while i < tris.len() {
        for &t in &s.across[tris[i]] {
            if !taken[t] && !seen.contains(&t) && on(t) {
                seen.insert(t);
                tris.push(t);
            }
        }
        i += 1;
    }
    let strips: BTreeSet<usize> = tris.iter().map(|&t| flats.of[t]).collect();
    if strips.len() < STRIPS {
        return None;
    }
    Some(Round {
        tris,
        axis: c.a,
        origin: add(scale(c.u, c.c.0), scale(c.w, c.c.1)),
        radius: c.r,
        concave: out < 0.0,
    })
}
