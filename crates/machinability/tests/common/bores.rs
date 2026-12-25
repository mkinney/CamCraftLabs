//! A block with a bore from the top and one from the bottom on one line (CamCraftLabs#1294), as
//! B-rep facts with a mesh. All sizes in mm; the block stands on z = 0.
//! Provenance: our own geometry, with the helpers of `shapes.rs` and `posts.rs`.
#![allow(dead_code)]

use crate::posts::{circle, square_ring};
use crate::shapes::{P, Shape, Z, band, closed, down, rect, up, walls};
use machinability::brep::Brep;

/// The size of the block, and its faces.
pub const BLOCK: [f64; 3] = [80.0, 60.0, 40.0];
pub const UPPER: usize = 6;
pub const LOWER: usize = 7;

/// `top` and `bottom`: the diameter and the depth of each bore. When the depths add up to the height
/// of the block, the two make one stepped hole, and the wider one is at the top.
pub fn bored(top: (f64, f64), bottom: (f64, f64)) -> Brep {
    let [x, y, h] = BLOCK;
    let (o, a, b) = (rect(x, y), circle(top.0 / 2.0), circle(bottom.0 / 2.0));
    let (upper, lower) = (h - top.1, bottom.1);
    let mut s = Shape::default();
    let ring = square_ring(&o, &b);
    let under = ring.iter().map(|p| down(p, 0.0));
    s.plane([0.0, 0.0, -1.0], under.collect());
    walls(&mut s, &o, &o, 0.0, h);
    s.plane(Z, square_ring(&o, &a).iter().map(|p| up(p, h)).collect());
    for (c, d, z) in [(&a, top.0, [upper, h]), (&b, bottom.0, [0.0, lower])] {
        let back: Vec<P> = closed(c).into_iter().rev().collect();
        s.round(d / 2.0, band(&back, &back, z[0], z[1]));
    }
    if upper > lower + 1e-9 {
        s.plane(Z, vec![up(&a, upper)]);
        s.plane([0.0, 0.0, -1.0], vec![down(&b, lower)]);
    } else {
        let next = |k: usize| (k + 1) % a.len();
        let quad = |k: usize| up(&[a[k], a[next(k)], b[next(k)], b[k]], upper);
        s.plane(Z, (0..a.len()).map(quad).collect());
    }
    let mut out = s.done();
    for f in [UPPER, LOWER] {
        out.faces[f].concave = Some(true);
    }
    out
}
