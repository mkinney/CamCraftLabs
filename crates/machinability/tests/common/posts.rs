//! Plates with a post on the top (CamCraftLabs#1293), as B-rep facts with a mesh. All sizes in mm;
//! every part stands on z = 0, with the post in the middle where nothing else is said.
//! Provenance: our own geometry, with the helpers of `shapes.rs`.
#![allow(dead_code)]

use crate::shapes::{P, Shape, Z, band, closed, down, rect, up, walls};
use machinability::brep::Brep;
use std::f64::consts::{FRAC_PI_4, TAU};

/// Steps round the post for each side of the plate.
const STEPS: usize = 12;

/// A plate `x` by `y` by `h` with a round post of diameter `d`, `tall` high.
pub fn post(plate: (f64, f64, f64), (d, tall): (f64, f64)) -> Brep {
    stepped(plate, &[(d, tall)])
}

/// A plate with round steps on each other, each narrower than the one below: (diameter, height).
pub fn stepped((x, y, h): (f64, f64, f64), steps: &[(f64, f64)]) -> Brep {
    let o = rect(x, y);
    let mut s = Shape::default();
    s.plane([0.0, 0.0, -1.0], vec![down(&o, 0.0)]);
    walls(&mut s, &o, &o, 0.0, h);
    let mut z = h;
    let mut below: Option<Vec<P>> = None;
    for (d, tall) in steps {
        let c = circle(d / 2.0);
        let ring = below.map_or_else(|| square_ring(&o, &c), |b| round_ring(&b, &c));
        s.plane(Z, ring.iter().map(|p| up(p, z)).collect());
        s.round(d / 2.0, band(&closed(&c), &closed(&c), z, z + tall));
        z += tall;
        below = Some(c);
    }
    if let Some(c) = below {
        s.plane(Z, vec![up(&c, z)]);
    }
    s.done()
}

/// A plate with a round pocket `wide` across and `deep` deep, and a post on its floor.
pub fn in_pocket(base: (f64, f64, f64), pocket: (f64, f64), post: (f64, f64)) -> Brep {
    near_wall(base, pocket, post, 0.0)
}

/// The same with the post `off` from the middle, along X.
pub fn near_wall(
    (x, y, h): (f64, f64, f64),
    (wide, deep): (f64, f64),
    (d, tall): (f64, f64),
    off: f64,
) -> Brep {
    let (o, w, c) = (rect(x, y), circle(wide / 2.0), circle(d / 2.0));
    let c: Vec<P> = c.iter().map(|p| [p[0] + off, p[1]]).collect();
    let (floor, end) = (h - deep, h - deep + tall);
    let mut s = Shape::default();
    s.plane([0.0, 0.0, -1.0], vec![down(&o, 0.0)]);
    walls(&mut s, &o, &o, 0.0, h);
    s.plane(Z, square_ring(&o, &w).iter().map(|p| up(p, h)).collect());
    let back: Vec<P> = closed(&w).into_iter().rev().collect();
    s.round(wide / 2.0, band(&back, &back, floor, h));
    s.plane(Z, round_ring(&w, &c).iter().map(|p| up(p, floor)).collect());
    s.round(d / 2.0, band(&closed(&c), &closed(&c), floor, end));
    s.plane(Z, vec![up(&c, end)]);
    let mut out = s.done();
    // The bottom, four sides and the top come before the wall of the pocket.
    out.faces[6].concave = Some(true);
    out.faces[8].origin = Some([off, 0.0, 0.0]);
    out
}

/// Points round the circle, from -135 degrees: the first of each side of the plate is on the line
/// to its corner.
pub fn circle(r: f64) -> Vec<P> {
    let n = 4 * STEPS;
    let at = |i: usize| -3.0 * FRAC_PI_4 + TAU * i as f64 / n as f64;
    (0..n).map(|i| [r * at(i).cos(), r * at(i).sin()]).collect()
}

/// The face between two circles.
fn round_ring(outer: &[P], c: &[P]) -> Vec<Vec<P>> {
    let next = |k: usize| (k + 1) % c.len();
    let quad = |k: usize| vec![outer[k], outer[next(k)], c[next(k)], c[k]];
    (0..c.len()).map(quad).collect()
}

/// The face between the plate's outline and the circle in it.
pub fn square_ring(outer: &[P], c: &[P]) -> Vec<Vec<P>> {
    let mut ring = Vec::new();
    for (k, a) in outer.iter().enumerate() {
        let b = outer[(k + 1) % 4];
        let on = |i: usize| c[(k * STEPS + i) % c.len()];
        for i in 0..STEPS {
            let corner = if i < STEPS / 2 { *a } else { b };
            ring.push(vec![corner, on(i + 1), on(i)]);
        }
        ring.push(vec![*a, b, on(STEPS / 2)]);
    }
    ring
}
