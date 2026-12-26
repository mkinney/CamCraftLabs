//! Plates with a point at both ends or cut corners, and plates with a slot in the top or a hole in
//! one side (CamCraftLabs#1212), as B-rep facts with a mesh. All sizes in mm.
//! Provenance: our own geometry, with the helpers of `shapes.rs`.
#![allow(dead_code)]

use crate::shapes::{P, Shape, Z, closed, down, rect, up, walls};
use machinability::brep::Brep;
use machinability::geom::V;

const HIGH: f64 = 20.0;

/// The outline of a plate `wide` across with two side walls `side` long along X and a 90 degree
/// point at both ends. In `plates::plate` the side walls are faces 1 and 4.
pub fn two_points(side: f64, wide: f64) -> Vec<P> {
    let (x, y) = (side / 2.0, wide / 2.0);
    vec![
        [-x, -y],
        [x, -y],
        [x + y, 0.0],
        [x, y],
        [-x, y],
        [-x - y, 0.0],
    ]
}

/// The outline of a rectangle `x` by `y` with its four corners cut at 45 degrees, `c` along each
/// side. In `plates::plate` the two sides along X are faces 1 and 5.
pub fn chamfered(x: f64, y: f64, c: [f64; 4]) -> Vec<P> {
    let (x, y) = (x / 2.0, y / 2.0);
    vec![
        [c[0] - x, -y],
        [x - c[1], -y],
        [x, c[1] - y],
        [x, y - c[2]],
        [x - c[2], y],
        [c[3] - x, y],
        [-x, y - c[3]],
        [-x, c[0] - y],
    ]
}

/// The outline with an open slot `wide` wide and `deep` deep in the middle of each of its `sides`.
pub fn slotted(outline: &[P], sides: &[usize], wide: f64, deep: f64) -> Vec<P> {
    let mut out = Vec::new();
    for (k, a) in outline.iter().enumerate() {
        out.push(*a);
        if sides.contains(&k) {
            let b = outline[(k + 1) % outline.len()];
            let (x, y) = (b[0] - a[0], b[1] - a[1]);
            let long = x.hypot(y);
            let (x, y) = (x / long, y / long);
            // `u` along the side from its start, `v` into the plate.
            let at = |u: f64, v: f64| [a[0] + u * x - v * y, a[1] + u * y + v * x];
            let (from, to) = ((long - wide) / 2.0, (long + wide) / 2.0);
            out.extend([at(from, 0.0), at(from, deep), at(to, deep), at(to, 0.0)]);
        }
    }
    out
}

/// The `outline` turned so that its side `k` is the first one, along X and looking to -Y, as
/// `with_hole` expects.
pub fn from_side(outline: &[P], k: usize) -> Vec<P> {
    let n = outline.len();
    let (a, b) = (outline[k], outline[(k + 1) % n]);
    let (x, y) = (b[0] - a[0], b[1] - a[1]);
    let long = x.hypot(y);
    let (c, s) = (x / long, y / long);
    (0..n)
        .map(|i| outline[(k + i) % n])
        .map(|p| [c * p[0] + s * p[1], c * p[1] - s * p[0]])
        .collect()
}

/// The part of a convex polygon where `n . p` is at least `least`.
fn clip(p: &[P], n: P, least: f64) -> Vec<P> {
    let over = |q: P| n[0] * q[0] + n[1] * q[1] - least;
    let mut out = Vec::new();
    for (a, b) in p.iter().zip(p.iter().cycle().skip(1)) {
        let (s, t) = (over(*a), over(*b));
        if s >= 0.0 {
            out.push(*a);
        }
        if s * t < 0.0 {
            let k = s / (s - t);
            out.push([a[0] + k * (b[0] - a[0]), a[1] + k * (b[1] - a[1])]);
        }
    }
    out
}

/// A plate 20 thick with the convex `outline` and a slot from corner `lo` to corner `hi` in its top,
/// `deep` deep, along the axes of the file.
pub fn with_slot(outline: &[P], (lo, hi): (P, P), deep: f64) -> Brep {
    let mut s = Shape::default();
    s.plane([0.0, 0.0, -1.0], vec![down(outline, 0.0)]);
    walls(&mut s, outline, outline, 0.0, HIGH);
    let level = clip(&clip(outline, [0.0, 1.0], lo[1]), [0.0, -1.0], -hi[1]);
    let round = [
        clip(outline, [0.0, 1.0], hi[1]),
        clip(outline, [0.0, -1.0], -lo[1]),
        clip(&level, [1.0, 0.0], hi[0]),
        clip(&level, [-1.0, 0.0], -lo[0]),
    ];
    s.plane(Z, round.iter().map(|p| up(p, HIGH)).collect());
    let slot = [lo, [hi[0], lo[1]], hi, [lo[0], hi[1]]];
    let back: Vec<P> = slot.iter().rev().copied().collect();
    walls(&mut s, &back, &back, HIGH - deep, HIGH);
    s.plane(Z, vec![up(&slot, HIGH - deep)]);
    s.done()
}

/// A plate 20 thick with the convex `outline`, its first side along X and looking to -Y, and a blind
/// hole of diameter `d` in the middle of that side, `deep` deep and square to it.
pub fn with_hole(outline: &[P], d: f64, deep: f64) -> Brep {
    hole_in(outline, &[outline.to_vec()], d, deep)
}

/// The same for an outline that need not be convex; `pieces` are the convex pieces of its area.
pub fn hole_in(outline: &[P], pieces: &[Vec<P>], d: f64, deep: f64) -> Brep {
    hole_in_high(outline, pieces, HIGH, [d, deep])
}

/// The same for a plate `high` thick, more than `d` and no more than its first side is long.
pub fn hole_in_high(outline: &[P], pieces: &[Vec<P>], high: f64, [d, deep]: P) -> Brep {
    let (a, b) = (outline[0], outline[1]);
    let (mid, half) = ((a[0] + b[0]) / 2.0, (b[0] - a[0]) / 2.0);
    // A point of the side: `u` along X from its middle, `v` up from half its height, `w` into it.
    let at = |[u, v]: P, w: f64| -> V { [mid + u, a[1] + w, high / 2.0 + v] };
    let flat = |p: &[P], w: f64| -> Vec<V> { p.iter().map(|q| at(*q, w)).collect() };
    let mut s = Shape::default();
    let bottom = pieces.iter().map(|p| down(p, 0.0)).collect();
    s.plane([0.0, 0.0, -1.0], bottom);
    s.plane(Z, pieces.iter().map(|p| up(p, high)).collect());
    for k in 1..outline.len() {
        let (p, q) = (outline[k], outline[(k + 1) % outline.len()]);
        let long = (q[0] - p[0]).hypot(q[1] - p[1]);
        let n = [(q[1] - p[1]) / long, (p[0] - q[0]) / long, 0.0];
        let quad = vec![
            [p[0], p[1], 0.0],
            [q[0], q[1], 0.0],
            [q[0], q[1], high],
            [p[0], p[1], high],
        ];
        s.plane(n, vec![quad]);
    }
    // The side: the ring from the circle to a square as high as the plate, and what is beside it.
    let circle: Vec<P> = (0..48)
        .map(|i| (7.5 * f64::from(i)).to_radians().sin_cos())
        .map(|(s, c)| [d / 2.0 * c, d / 2.0 * s])
        .collect();
    let square: Vec<P> = circle
        .iter()
        .map(|p| p.map(|x| x * high / 2.0 / p[0].abs().max(p[1].abs())))
        .collect();
    let (i, o) = (closed(&circle), closed(&square));
    let mut side: Vec<Vec<V>> = (1..i.len())
        .map(|k| flat(&[o[k - 1], o[k], i[k], i[k - 1]], 0.0))
        .collect();
    for x in [-1.0, 1.0] {
        let middle = x * (half + high / 2.0) / 2.0;
        let beside: Vec<P> = rect(half - high / 2.0, high)
            .iter()
            .map(|p| [p[0] + middle, p[1]])
            .collect();
        side.push(flat(&beside, 0.0));
    }
    s.plane([0.0, -1.0, 0.0], side);
    let wall = |k: usize| {
        vec![
            at(i[k - 1], 0.0),
            at(i[k], 0.0),
            at(i[k], deep),
            at(i[k - 1], deep),
        ]
    };
    s.round(d / 2.0, (1..i.len()).map(wall).collect());
    s.plane([0.0, -1.0, 0.0], vec![flat(&circle, deep)]);
    let mut b = s.done();
    // `round` makes the outside of an upright cylinder: this one lies, and is hollow.
    for f in b.faces.iter_mut().filter(|f| f.kind == "cylinder") {
        f.axis = Some([0.0, 1.0, 0.0]);
        f.origin = Some(at([0.0, 0.0], 0.0));
        f.concave = Some(true);
        f.normal = [-1.0, 0.0, 0.0];
    }
    b
}
