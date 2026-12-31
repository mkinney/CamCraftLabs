//! A plate with round through holes and loose square bars over it, as STEP text (CamCraftLabs#1617).
//! Our own code; the entities are those of ISO 10303-42.

use super::{P, Step, X, Y, Z};

/// A box from the corner `lo` to the corner `hi`.
pub type Bar = (P, P);

/// The six faces of the box `bar`, with holes (x, y, radius) from its top to its bottom.
pub(super) fn faces(s: &mut Step, (lo, hi): Bar, holes: &[(f64, f64, f64)]) -> Vec<usize> {
    let xy = [
        [lo[0], lo[1]],
        [hi[0], lo[1]],
        [hi[0], hi[1]],
        [lo[0], hi[1]],
    ];
    let low = xy.map(|q| s.vertex([q[0], q[1], lo[2]]));
    let high = xy.map(|q| s.vertex([q[0], q[1], hi[2]]));
    let next = |i: usize| (i + 1) % 4;
    let around_low = [0, 1, 2, 3].map(|i| s.line(low[i], low[next(i)]));
    let around_high = [0, 1, 2, 3].map(|i| s.line(high[i], high[next(i)]));
    let up = [0, 1, 2, 3].map(|i| s.line(low[i], high[i]));
    let mut out = Vec::new();
    let mut tops: Vec<Vec<(usize, bool)>> = vec![around_high.map(|e| (e, true)).to_vec()];
    let mut bottoms = vec![around_low.iter().rev().map(|e| (*e, false)).collect()];
    for (x, y, r) in holes {
        let (a, b) = ([x + r, *y, lo[2]], [x + r, *y, hi[2]]);
        let (va, vb) = (s.vertex(a), s.vertex(b));
        let ring_low = s.arc(va, va, [*x, *y, lo[2]], Z, X, *r);
        let ring_high = s.arc(vb, vb, [*x, *y, hi[2]], Z, X, *r);
        let seam = s.line(va, vb);
        let wall = s.cylinder([*x, *y, lo[2]], Z, X, *r);
        let round = [
            (seam, true),
            (ring_high, true),
            (seam, false),
            (ring_low, false),
        ];
        out.push(s.face(wall, false, &round));
        tops.push(vec![(ring_high, false)]);
        bottoms.push(vec![(ring_low, true)]);
    }
    for (loops, z, normal) in [(&tops, hi[2], Z), (&bottoms, lo[2], [0.0, 0.0, -1.0])] {
        let plane = s.plane([0.0, 0.0, z], normal, X);
        let loops: Vec<&[(usize, bool)]> = loops.iter().map(|l| &l[..]).collect();
        out.push(s.face_with_holes(plane, true, &loops));
    }
    let normals = [[0.0, -1.0, 0.0], X, Y, [-1.0, 0.0, 0.0]];
    for i in 0..4 {
        let j = next(i);
        let side = s.plane(low[i].1, normals[i], Z);
        let round = [
            (around_low[i], true),
            (up[j], true),
            (around_high[i], false),
            (up[i], false),
        ];
        out.push(s.face(side, true, &round));
    }
    out
}

/// A plate from z = 0, `size` (x, y, z) large, with `holes` (x, y, radius) through it and `bars`
/// that touch nothing.
pub fn plate(size: P, holes: &[(f64, f64, f64)], bars: &[Bar]) -> String {
    let mut s = Step::new();
    let mut all = faces(&mut s, ([0.0; 3], size), holes);
    for bar in bars {
        all.extend(faces(&mut s, *bar, &[]));
    }
    s.text(&all)
}
