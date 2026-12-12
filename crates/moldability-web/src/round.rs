//! Finds the cylinder faces of a triangle solid: from two flat strips that bend into each other,
//! the axis is the line they bend round and the circle goes through their three rims; both are then
//! fitted to the whole strips whose corners lie on that circle and whose normals point to the axis
//! or away from it. Three strips at least, so a single bend between two walls is never a cylinder.
//!
//! A few strips of a cone, a ball, a fillet ring or a freeform wall lie near a circle too. They are
//! told apart by their fit: the corners of a cylinder are on its circle, so a looser tolerance finds
//! the same face, while a piece of another wall grows with the tolerance. Such a piece is refused.
//! Provenance: our own geometry; the circle is a plain least-squares fit.

use crate::segment::{Flats, STEP_DEG, bends, reach};
use crate::stl::Solid;
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;

/// The two strips of a start differ in width by at most this factor (a circle is cut in equal
/// steps; a wall beside the first strip of a rounding is much wider).
const EVEN: f64 = 1.6;
/// How far a corner may lie from the circle, as a share of the radius (at least `Solid::weld`).
const ON_CIRCLE: f64 = 6e-5;
/// The looser tolerance, in times the one above. The distance of a curved wall from its best circle
/// grows with the square of the width, so there a piece gets about 4 times as wide.
const LOOSER: f64 = 16.0;
/// The least share of the looser face that the face must have: the rest is the first strip of a
/// blend beside it.
const SHARE: f64 = 0.7;
/// The most that a strip of a round face leans along the axis (the sine; about 0.6 degrees): the
/// first strip of a blend leans more.
const LEAN: f64 = 0.01;
/// As `LEAN`, in the loosest search.
const LOOSE_LEAN: f64 = 0.3;
/// The fewest strips of a round face.
const STRIPS: usize = 3;
/// The least turn of a round face from its first strip to its last (degrees).
const TURN_DEG: f64 = 10.0;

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
    /// The bend between two neighbouring strips, in radians.
    step: f64,
}

impl Circle {
    /// A circle with no centre yet, about the direction `a`; `n` is any direction not along it.
    fn about(a: V, n: V, step: f64) -> Circle {
        let mut a = unit(a);
        // An axis within single precision of X, Y or Z is that axis.
        for k in 0..3 {
            if a[k].abs() > 1.0 - 1e-8 {
                a = [0.0; 3];
                a[k] = 1.0;
            }
        }
        let u = unit(sub(n, scale(a, dot(n, a))));
        Circle {
            a,
            u,
            w: cross(a, u),
            c: (0.0, 0.0),
            r: 0.0,
            step,
        }
    }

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
    // Large triangles first: a straight wall is found before the small strips of a blend beside it.
    let mut order: Vec<usize> = (0..s.t.len()).collect();
    order.sort_by(|a, b| s.area[*b].total_cmp(&s.area[*a]));
    for t in order {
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
            if let Some(r) = face(s, flats, c, t, &taken, &mut tried) {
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
    let a = cross(flats.n[f], flats.n[g]);
    if len(a) < 1e-9 {
        return None;
    }
    let mut c = Circle::about(a, flats.n[f], len(a).atan2(dot(flats.n[f], flats.n[g])));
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

/// The axis and the circle fitted to the strips of `tris`.
fn fit(s: &Solid, flats: &Flats, c: &Circle, seed: usize, tris: &[usize]) -> Option<Circle> {
    // The axis is square to the normals; a strip that leans is of a blend, and large strips count
    // more.
    let n = flats.n[flats.of[seed]];
    let a = tris.iter().fold([0.0; 3], |m, &t| {
        let x = cross(n, flats.n[flats.of[t]]);
        let lean = dot(flats.n[flats.of[t]], c.a).abs();
        let w = if lean < LEAN { s.area[t] } else { 0.0 };
        add(m, scale(x, if dot(x, c.a) < 0.0 { -w } else { w }))
    });
    if len(a) < 1e-9 {
        return None;
    }
    let mut c = Circle::about(a, n, c.step);
    // Each corner counts by the area of its triangles, so the thin first strip of a blend that came
    // with a wall does not move the circle.
    let p: Vec<((f64, f64), f64)> = tris
        .iter()
        .flat_map(|&t| s.t[t].map(|i| (c.flat(s.v[i]), s.area[t])))
        .collect();
    let count = p.iter().map(|q| q.1).sum::<f64>();
    let sum = |f: &dyn Fn(f64, f64) -> f64| p.iter().map(|(q, w)| w * f(q.0, q.1)).sum::<f64>();
    let (mx, my) = (sum(&|x, _| x) / count, sum(&|_, y| y) / count);
    let m = |f: &dyn Fn(f64, f64) -> f64| sum(&|x, y| f(x - mx, y - my));
    let (xx, yy, xy) = (m(&|x, _| x * x), m(&|_, y| y * y), m(&|x, y| x * y));
    let (zx, zy) = (
        m(&|x, y| (x * x + y * y) * x),
        m(&|x, y| (x * x + y * y) * y),
    );
    let d = 2.0 * (xx * yy - xy * xy);
    if d.abs() < 1e-18 {
        return None;
    }
    let (x, y) = ((zx * yy - zy * xy) / d, (zy * xx - zx * xy) / d);
    c.c = (mx + x, my + y);
    c.r = (x * x + y * y + (xx + yy) / count).sqrt();
    (c.r.is_finite() && c.r > 10.0 * s.weld).then_some(c)
}

/// The triangles of every connected strip on the circle, from `seed`: within `looser` times the
/// tolerance, and leaning along the axis by `LEAN` at most (`LOOSE_LEAN` in the loosest search).
fn grow(
    s: &Solid,
    flats: &Flats,
    c: &Circle,
    looser: f64,
    seed: usize,
    taken: &[bool],
) -> Vec<usize> {
    let tol = looser * (ON_CIRCLE * c.r).max(s.weld);
    let lean = if looser < LOOSER { LEAN } else { LOOSE_LEAN };
    let side = |t: usize| dot(s.n[t], unit(c.radial(centre(s, t))));
    let out = side(seed).signum();
    let chord = 2.0 * c.r * (STEP_DEG / 2.0).to_radians().sin() + tol;
    let on = |t: usize| {
        let r = s.t[t].map(|i| c.radial(s.v[i]));
        // Corners on the circle, no side across more than one step of it, and the normal along
        // the radius (a lid has its corners on the circle too, but faces along the axis).
        r.iter().all(|x| (len(*x) - c.r).abs() <= tol)
            && (0..3).all(|k| len(sub(r[(k + 1) % 3], r[k])) <= chord)
            && (side(t) * out > 0.9 || s.area[t] <= tol * c.r)
            && dot(s.n[t], c.a).abs() < lean
    };
    // Whole strips only: a face does not end on the diagonal of a strip. A strip can have small
    // triangles of the blend beside it that lie in its plane.
    let mut known: BTreeMap<usize, bool> = BTreeMap::new();
    let mut on = |t: usize| {
        let f = flats.of[t];
        *known.entry(f).or_insert_with(|| {
            let area = |all: bool| {
                let tris = flats.tris[f].iter().filter(|&&x| all || on(x));
                tris.map(|&x| s.area[x]).sum::<f64>()
            };
            area(false) >= 0.9 * area(true)
        })
    };
    if !on(seed) {
        return Vec::new();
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
    tris
}

fn centre(s: &Solid, t: usize) -> V {
    let m = s.t[t].iter().fold([0.0; 3], |m, &i| add(m, s.v[i]));
    scale(m, 1.0 / 3.0)
}

/// How far `tris` turn about the axis, in radians: by their normals and by their places on the
/// circle. The two agree on a cylinder; on a saddle a wide circle can go through corners that lie
/// close to each other.
fn turns(s: &Solid, flats: &Flats, c: &Circle, tris: &[usize], out: f64) -> (f64, f64) {
    // A whole turn less the widest gap between two directions.
    let turn = |dir: &dyn Fn(usize) -> V| {
        let mut at: Vec<f64> = tris
            .iter()
            .map(|&t| dir(t))
            .map(|d| dot(d, c.w).atan2(dot(d, c.u)))
            .collect();
        at.sort_by(f64::total_cmp);
        let over = at.first().zip(at.last()).map_or(TAU, |(a, b)| a + TAU - b);
        TAU - at.windows(2).map(|x| x[1] - x[0]).fold(over, f64::max)
    };
    (
        turn(&|t| flats.n[flats.of[t]]),
        turn(&|t| scale(c.radial(centre(s, t)), out)),
    )
}

/// True when the faces past an end of `tris` along the axis are about as long as its longest strip
/// and bend by a small step: one segment of a fillet ring or of a ball is a cylinder by itself, and
/// the wall goes on beside it. A cylinder that runs into a rounding is longer than the rounding's
/// first strip.
fn goes_on(s: &Solid, flats: &Flats, c: &Circle, tris: &[usize], taken: &[bool]) -> bool {
    let own: BTreeSet<usize> = tris.iter().copied().collect();
    let strips: BTreeSet<usize> = tris.iter().map(|&t| flats.of[t]).collect();
    let longest = strips
        .iter()
        .map(|&f| {
            let (lo, hi) = flats.tris[f]
                .iter()
                .flat_map(|&t| s.t[t])
                .map(|i| dot(s.v[i], c.a))
                .fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
            hi - lo
        })
        .fold(0.0, f64::max);
    let middle = tris.iter().map(|&t| dot(centre(s, t), c.a)).sum::<f64>() / tris.len() as f64;
    // For the lower and the upper end: the length of the border, and how much of it goes on.
    let mut ends = [(0.0, 0.0); 2];
    for &t in tris {
        for k in 0..3 {
            let u = s.across[t][k];
            let (p, q) = (s.v[s.t[t][k]], s.v[s.t[t][(k + 1) % 3]]);
            let side = sub(q, p);
            if own.contains(&u) || dot(unit(side), c.a).abs() > 0.7 {
                continue;
            }
            let (f, g) = (flats.of[t], flats.of[u]);
            let next = reach(s, flats, g, p, q);
            let end = &mut ends[usize::from(dot(scale(add(p, q), 0.5), c.a) > middle)];
            end.0 += len(side);
            if !taken[u]
                && bends(flats.n[f], flats.n[g])
                && longest.max(next) <= EVEN * longest.min(next)
            {
                end.1 += len(side);
            }
        }
    }
    ends.iter().any(|(all, on)| *on > 0.5 * all)
}

/// The round face about `seed` from its first circle; None when it has too few strips or is a piece
/// of another curved wall.
fn face(
    s: &Solid,
    flats: &Flats,
    first: Circle,
    seed: usize,
    taken: &[bool],
    tried: &mut BTreeSet<(usize, usize)>,
) -> Option<Round> {
    let near = grow(s, flats, &first, LOOSER, seed, taken);
    let found = fitted(s, flats, first, seed, &near, taken);
    if found.is_none() {
        // The same piece from another pair of its strips would be refused again.
        let own: BTreeSet<usize> = near.iter().copied().collect();
        for &t in &near {
            for &u in s.across[t].iter().filter(|u| own.contains(u)) {
                let (f, g) = (flats.of[t], flats.of[u]);
                tried.insert((f.min(g), f.max(g)));
            }
        }
    }
    found
}

fn fitted(
    s: &Solid,
    flats: &Flats,
    first: Circle,
    seed: usize,
    near: &[usize],
    taken: &[bool],
) -> Option<Round> {
    let enough = |tris: &[usize]| {
        let strips: BTreeSet<usize> = tris.iter().map(|&t| flats.of[t]).collect();
        strips.len() >= STRIPS
    };
    let mut c = first;
    let mut tris = near.to_vec();
    // Each fit drops more of what the looser start took of the faces beside it.
    for looser in [4.0, 2.0, 1.0, 1.0] {
        if !enough(&tris) {
            return None;
        }
        c = fit(s, flats, &c, seed, &tris)?;
        tris = grow(s, flats, &c, looser, seed, taken);
    }
    if !enough(&tris) {
        return None;
    }
    let out = dot(s.n[seed], c.radial(centre(s, seed))).signum();
    let (normals, places) = turns(s, flats, &c, &tris, out);
    if normals < TURN_DEG.to_radians() || (normals - places).abs() > 0.5 * normals {
        return None;
    }
    let loose = grow(s, flats, &c, LOOSER, seed, taken);
    let area = |tris: &[usize]| tris.iter().map(|&t| s.area[t]).sum::<f64>();
    // A further strip turns by a whole step more; the first strip of a blend by next to nothing.
    let further = turns(s, flats, &c, &loose, out).0 - normals;
    if area(&tris) < SHARE * area(&loose)
        || further > 0.25 * c.step
        || goes_on(s, flats, &c, &tris, taken)
    {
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
