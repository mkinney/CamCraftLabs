//! Plates whose walls do not all lie along their outside (CamCraftLabs#1212): turned pockets, and
//! outlines with slanted sides, as B-rep facts with a mesh. All sizes in mm.
//! Provenance: our own geometry, with the helpers of `shapes.rs`.
#![allow(dead_code)]

use crate::shapes::{P, Shape, Z, band, closed, down, pocket, rect, up, walls};
use machinability::brep::Brep;

/// A plate 108 x 108 x 20 on a foot 8 x 8 x 5 under its middle, with 3 x 3 pockets 22 x 22 in the
/// top, `deep` deep and each turned `turn` degrees (0 to 45) in the plate.
pub fn pocketed(turn: f64, deep: f64) -> Brep {
    let (low, high) = (5.0, 25.0);
    let (sin, cos) = turn.to_radians().sin_cos();
    let moved = |p: Vec<P>, c: P| p.iter().map(|q| [q[0] + c[0], q[1] + c[1]]).collect();
    let mid = |k: usize| 36.0 * k as f64 - 36.0;
    let cells: Vec<P> = (0..9).map(|k| [mid(k % 3), mid(k / 3)]).collect();
    // The face between two outlines, in triangles: it is not convex when the inner one is turned.
    let ring = |o: &[P], i: &[P]| -> Vec<Vec<P>> {
        let (o, i) = (closed(o), closed(i));
        let pair = |k: usize| [vec![o[k - 1], o[k], i[k - 1]], vec![o[k], i[k], i[k - 1]]];
        (1..o.len()).flat_map(pair).collect()
    };
    let mut s = Shape::default();
    let (mut top, mut bottom) = (Vec::new(), Vec::new());
    for (k, c) in cells.iter().enumerate() {
        let cell: Vec<P> = moved(rect(36.0, 36.0), *c);
        let hole = rect(22.0, 22.0)
            .iter()
            .map(|p| [cos * p[0] - sin * p[1], sin * p[0] + cos * p[1]])
            .collect();
        let hole: Vec<P> = moved(hole, *c);
        top.extend(ring(&cell, &hole).iter().map(|p| up(p, high)));
        let back: Vec<P> = hole.iter().rev().copied().collect();
        walls(&mut s, &back, &back, high - deep, high);
        s.plane(Z, vec![up(&hole, high - deep)]);
        if k == 4 {
            bottom.extend(ring(&cell, &rect(8.0, 8.0)).iter().map(|p| down(p, low)));
        } else {
            bottom.push(down(&cell, low));
        }
    }
    s.plane(Z, top);
    s.plane([0.0, 0.0, -1.0], bottom);
    walls(&mut s, &rect(8.0, 8.0), &rect(8.0, 8.0), 0.0, low);
    s.plane([0.0, 0.0, -1.0], vec![down(&rect(8.0, 8.0), 0.0)]);
    let line = |p: fn(f64) -> P| [-54.0, -18.0, 18.0, 54.0].map(p);
    for (n, side) in [
        ([0.0, -1.0, 0.0], line(|t| [t, -54.0])),
        ([1.0, 0.0, 0.0], line(|t| [54.0, t])),
        ([0.0, 1.0, 0.0], line(|t| [-t, 54.0])),
        ([-1.0, 0.0, 0.0], line(|t| [-54.0, -t])),
    ] {
        s.plane(n, band(&side, &side, low, high));
    }
    s.done()
}

/// The outline of a taper `long` along X, `wide` at its left end and `narrow` at its right end.
/// In [`plate`] its narrow end is face 2 and its wide end face 4; 1 and 3 are the slanted sides.
pub fn taper(long: f64, wide: f64, narrow: f64) -> Vec<P> {
    let (x, a, b) = (long / 2.0, wide / 2.0, narrow / 2.0);
    vec![[-x, -a], [x, -b], [x, b], [-x, a]]
}

/// The outline of a plate `wide` along X with two parallel sides `side` high and a point of two 45
/// degree sides, square to each other. In [`plate`] the parallel sides are faces 2 and 5.
pub fn pointed(wide: f64, side: f64) -> Vec<P> {
    let (x, tall) = (wide / 2.0, side + wide / 2.0);
    let y = tall / 2.0;
    vec![[-x, -y], [x, -y], [x, side - y], [0.0, y], [-x, side - y]]
}

/// The outline of a gusset with two square legs of length `leg` along X and Y, and the square
/// corner between them cut at 45 degrees, `cut` along each leg.
pub fn gusset(leg: f64, cut: f64) -> Vec<P> {
    let k = leg / 3.0;
    vec![[cut - k, -k], [leg - k, -k], [-k, leg - k], [-k, cut - k]]
}

/// The outline of a regular polygon of `n` sides `wide` across its corners, with its first side
/// along X and looking to -Y, as `cuts::with_hole` expects (CamCraftLabs#1255).
pub fn polygon(n: usize, wide: f64) -> Vec<P> {
    let start = 270.0 - 180.0 / n as f64;
    (0..n)
        .map(|k| {
            let (s, c) = (start + 360.0 * k as f64 / n as f64).to_radians().sin_cos();
            [wide / 2.0 * c, wide / 2.0 * s]
        })
        .collect()
}

/// A plate 20 thick with the convex `outline` round the origin; `pocket_and_foot` adds a pocket 14
/// deep in the top (the outline times 0.6) and a foot 5 high under it (the outline times 0.15).
pub fn plate(outline: &[P], pocket_and_foot: bool) -> Brep {
    let times = |k: f64| -> Vec<P> { outline.iter().map(|p| p.map(|x| k * x)).collect() };
    let below = [0.0, 0.0, -1.0];
    let mut s = Shape::default();
    if !pocket_and_foot {
        s.plane(below, vec![down(outline, 0.0)]);
        walls(&mut s, outline, outline, 0.0, 20.0);
        s.plane(Z, vec![up(outline, 20.0)]);
        return s.done();
    }
    let foot = times(0.15);
    s.plane(below, vec![down(&foot, 0.0)]);
    walls(&mut s, outline, outline, 5.0, 25.0);
    walls(&mut s, &foot, &foot, 0.0, 5.0);
    let (o, i) = (closed(outline), closed(&foot));
    let ring = (1..o.len()).map(|k| down(&[o[k - 1], o[k], i[k], i[k - 1]], 5.0));
    s.plane(below, ring.collect());
    pocket(&mut s, outline, &times(0.6), 25.0, 14.0);
    s.done()
}
