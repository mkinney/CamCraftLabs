//! Blocks with a hole whose wall is no cylinder (CamCraftLabs#1081): a round bore that turns by 90
//! degrees inside the block, and a through hole whose wall is B-spline faces.
//! Provenance: our own test geometry; the entities are those of ISO 10303-42.

use crate::stepgen::{P, Step, X, Y, Z};
use std::collections::BTreeMap;

type P2 = [f64; 2];
type Loop = Vec<(usize, bool)>;

const DOWN: P = [0.0, 0.0, -1.0];
const BACK: P = [-1.0, 0.0, 0.0];

/// The six faces of the block from `lo` to `hi`. A hole is the side that it opens in (0 for the
/// bottom, 1 for the top, 2 for +x) and its loop.
fn block(s: &mut Step, lo: P, hi: P, holes: &[(usize, Loop)]) -> Vec<usize> {
    let corner =
        |k: usize| -> P { [0, 1, 2].map(|i| if (k >> i) & 1 == 1 { hi[i] } else { lo[i] }) };
    let v: Vec<_> = (0..8).map(|k| s.vertex(corner(k))).collect();
    let mut lines: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    // Each side counter-clockwise seen from outside.
    let sides = [
        ([0, 2, 3, 1], DOWN, X),
        ([4, 5, 7, 6], Z, X),
        ([1, 3, 7, 5], X, Z),
        ([0, 4, 6, 2], BACK, Z),
        ([0, 1, 5, 4], [0.0, -1.0, 0.0], X),
        ([2, 6, 7, 3], Y, X),
    ];
    let mut faces = Vec::new();
    for (k, (c, normal, x)) in sides.into_iter().enumerate() {
        let mut outer: Loop = Vec::new();
        for i in 0..4 {
            let (a, b) = (c[i], c[(i + 1) % 4]);
            let key = (a.min(b), a.max(b));
            let e = *(lines.entry(key)).or_insert_with(|| s.line(v[key.0], v[key.1]));
            outer.push((e, a < b));
        }
        let mut loops: Vec<&[(usize, bool)]> = vec![&outer];
        loops.extend(holes.iter().filter(|h| h.0 == k).map(|h| h.1.as_slice()));
        let plane = s.plane(corner(c[0]), normal, x);
        faces.push(s.face_with_holes(plane, true, &loops));
    }
    faces
}

/// A block with a round bore of radius `r` that goes up from the bottom, turns 90 degrees with the
/// radius `bend` and leaves through the side +x, `beside` mm from the other sides: a cylinder, a
/// torus and a cylinder, each as two half turns with the seams in the plane of the bend.
pub fn bent_bore(r: f64, bend: f64, beside: f64) -> String {
    let mut s = Step::new();
    let straight = 5.0;
    let (turn, top, end) = ([bend, 0.0, straight], straight + bend, bend + straight);
    // Along the bore: a point of its axis, its direction, and the way to the centre of the bend.
    let cuts = [
        ([0.0; 3], Z, X),
        ([0.0, 0.0, straight], Z, X),
        ([bend, 0.0, top], X, DOWN),
        ([end, 0.0, top], X, DOWN),
    ];
    let mut rings = Vec::new();
    for (o, d, u) in cuts {
        let at = |k: f64| [0, 1, 2].map(|i| o[i] + k * r * u[i]);
        let (p, q) = (s.vertex(at(1.0)), s.vertex(at(-1.0)));
        let half = [s.arc(p, q, o, d, u, r), s.arc(q, p, o, d, u.map(|x| -x), r)];
        rings.push(([p, q], half));
    }
    let mut wall = Vec::new();
    for k in 0..3 {
        let ((a, from), (b, to)) = (rings[k], rings[k + 1]);
        let along = if k == 1 {
            [
                s.arc(a[0], b[0], turn, Y, BACK, bend - r),
                s.arc(a[1], b[1], turn, Y, BACK, bend + r),
            ]
        } else {
            [s.line(a[0], b[0]), s.line(a[1], b[1])]
        };
        for h in 0..2 {
            let surface = if k == 1 {
                s.torus(turn, Y, BACK, bend, r)
            } else {
                s.cylinder(cuts[k].0, cuts[k].1, cuts[k].2, r)
            };
            let round = [
                (along[h], true),
                (to[h], true),
                (along[1 - h], false),
                (from[h], false),
            ];
            wall.push(s.face(surface, false, &round));
        }
    }
    let half = r + beside;
    let holes = [
        (0, vec![(rings[0].1[0], true), (rings[0].1[1], true)]),
        (2, vec![(rings[3].1[1], false), (rings[3].1[0], false)]),
    ];
    let (lo, hi) = ([-half, -half, 0.0], [end, half, top + half]);
    let mut faces = block(&mut s, lo, hi, &holes);
    faces.extend(wall);
    s.text(&faces)
}

/// A piece of the outline of a through hole, counter-clockwise: a straight one, a cubic Bezier, or
/// an exact half circle about a centre as a rational cubic (weights 1, 1/3, 1/3, 1).
pub enum Piece {
    Line(P2, P2),
    Cubic([P2; 4]),
    Half { from: P2, centre: P2 },
}

/// The outline of an ellipse with the half axes `a` and `b`, as four cubic Beziers.
pub fn quarters(a: f64, b: f64) -> Vec<Piece> {
    let k = 0.552_284_75;
    let turn = [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]];
    let one = |i: usize| {
        let (u, w): (P2, P2) = (turn[i], turn[(i + 1) % 4]);
        let at = |m: f64, n: f64| [a * (m * u[0] + n * w[0]), b * (m * u[1] + n * w[1])];
        Piece::Cubic([at(1.0, 0.0), at(1.0, k), at(k, 1.0), at(0.0, 1.0)])
    };
    (0..4).map(one).collect()
}

/// A slot along x: two exact half circles of radius `r`, `long` mm apart. With 0 it is a round hole
/// in two halves.
pub fn slot(r: f64, long: f64) -> Vec<Piece> {
    let l = long / 2.0;
    let half = |c: f64| Piece::Half {
        from: [c * l, -c * r],
        centre: [c * l, 0.0],
    };
    if long <= 0.0 {
        return vec![half(1.0), half(-1.0)];
    }
    vec![
        half(1.0),
        Piece::Line([l, r], [-l, r]),
        half(-1.0),
        Piece::Line([-l, -r], [l, -r]),
    ]
}

/// A plate of 50 x 50 mm, `high` mm thick, with a through hole of this outline in the middle.
pub fn plate(high: f64, outline: &[Piece]) -> String {
    let mut s = Step::new();
    let start = |p: &Piece| match p {
        Piece::Line(a, _) => *a,
        Piece::Cubic(c) => c[0],
        Piece::Half { from, .. } => *from,
    };
    let at = |p: P2, z: f64| -> P { [p[0], p[1], z] };
    let n = outline.len();
    let ends: Vec<_> = (outline.iter())
        .map(|p| [0.0, high].map(|z| s.vertex(at(start(p), z))))
        .collect();
    let up: Vec<usize> = ends.iter().map(|e| s.line(e[0], e[1])).collect();
    let (mut wall, mut rims) = (Vec::new(), [Vec::new(), Vec::new()]);
    for (i, p) in outline.iter().enumerate() {
        let j = (i + 1) % n;
        for (k, z) in [0.0, high].into_iter().enumerate() {
            let (a, b) = (ends[i][k], ends[j][k]);
            rims[k].push(match p {
                Piece::Line(..) => s.line(a, b),
                Piece::Cubic(c) => s.bspline_edge(a, b, 3, &c.map(|q| at(q, z))),
                Piece::Half { from, centre } => {
                    let d = [from[0] - centre[0], from[1] - centre[1]];
                    let r = d[0].hypot(d[1]);
                    s.arc(a, b, at(*centre, z), Z, [d[0] / r, d[1] / r, 0.0], r)
                }
            });
        }
        let rows = |c: [P2; 4]| [0.0, high].map(|z| c.map(|q| at(q, z)).to_vec());
        let surface = match p {
            Piece::Line(a, b) => {
                let d = [b[0] - a[0], b[1] - a[1]];
                let l = d[0].hypot(d[1]);
                s.plane(at(*a, 0.0), [-d[1] / l, d[0] / l, 0.0], Z)
            }
            Piece::Cubic(c) => s.bspline((1, 3), &rows(*c), None),
            Piece::Half { from, centre } => {
                let d = [from[0] - centre[0], from[1] - centre[1]];
                let to = [centre[0] - d[0], centre[1] - d[1]];
                let far = |q: P2| [q[0] - 2.0 * d[1], q[1] + 2.0 * d[0]];
                let w = vec![1.0, 1.0 / 3.0, 1.0 / 3.0, 1.0];
                let c = [*from, far(*from), far(to), to];
                s.bspline((1, 3), &rows(c), Some(&[w.clone(), w]))
            }
        };
        let round = [
            (up[i], true),
            (rims[1][i], true),
            (up[j], false),
            (rims[0][i], false),
        ];
        wall.push(s.face(surface, true, &round));
    }
    let holes = [
        (0, rims[0].iter().map(|e| (*e, true)).collect()),
        (1, rims[1].iter().rev().map(|e| (*e, false)).collect()),
    ];
    let mut faces = block(&mut s, [-25.0, -25.0, 0.0], [25.0, 25.0, high], &holes);
    faces.extend(wall);
    s.text(&faces)
}
