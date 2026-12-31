//! Solids with flat faces only, from the corners of each face (CamCraftLabs#1630, CamCraftLabs#1629):
//! a block with an open slot, and a sheet whose two walls stand at an inside corner of its floor. Our
//! own code and our own shapes.

use super::{P, Step};
use std::collections::BTreeMap;

/// The outside of a bend of 90 degrees: its axis goes through `o`, and its face has the corners `at`.
/// The two short sides of the face, from the first corner to the second and from the third to the
/// fourth, are arcs.
pub struct Bend {
    pub o: P,
    pub at: [P; 4],
}

/// The solid with these flat faces, each the corners of one loop, counter-clockwise seen from outside,
/// and with these bends.
pub fn solid(faces: &[Vec<P>], bends: &[Bend]) -> String {
    let mut s = Step::new();
    let key = |p: P| p.map(|x| (x * 1e4).round() as i64);
    let minus = |a: P, b: P| [0, 1, 2].map(|k| a[k] - b[k]);
    let cross = |a: P, b: P| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let unit = |a: P| {
        let long = a.iter().map(|x| x * x).sum::<f64>().sqrt();
        a.map(|x| x / long)
    };
    // The arc between two corners: its centre, its axis and its radius.
    let arc = |a: P, b: P| {
        let mut all = bends.iter().flat_map(|x| [(x, 0, 1), (x, 2, 3)]);
        let (x, i, _) = all.find(|(x, i, j)| {
            let ends = [key(x.at[*i]), key(x.at[*j])];
            ends == [key(a), key(b)] || ends == [key(b), key(a)]
        })?;
        let along = unit(minus(x.at[2], x.at[1]));
        let far: f64 = (0..3).map(|k| (x.at[i][k] - x.o[k]) * along[k]).sum();
        let o = [0, 1, 2].map(|k| x.o[k] + far * along[k]);
        let (p, q) = (minus(a, o), minus(b, o));
        let r = p.iter().map(|x| x * x).sum::<f64>().sqrt();
        Some((o, unit(cross(p, q)), r))
    };
    let mut corners = BTreeMap::new();
    let mut edges: BTreeMap<_, usize> = BTreeMap::new();
    let mut ids = Vec::new();
    let mut shared = 0;
    let flat = faces.iter().map(|lp| (lp.as_slice(), None));
    let round = bends.iter().map(|b| (b.at.as_slice(), Some(b.o)));
    for (lp, axis) in flat.chain(round) {
        let at: Vec<(usize, P)> = lp
            .iter()
            .map(|p| *corners.entry(key(*p)).or_insert_with(|| s.vertex(*p)))
            .collect();
        let mut round = Vec::new();
        let mut n = [0.0; 3];
        for (i, a) in at.iter().enumerate() {
            let b = at[(i + 1) % at.len()];
            for (k, x) in n.iter_mut().enumerate() {
                let (u, v) = ((k + 1) % 3, (k + 2) % 3);
                *x += (a.1[u] - b.1[u]) * (a.1[v] + b.1[v]);
            }
            round.push(if let Some(e) = edges.get(&(b.0, a.0)) {
                shared += 1;
                (*e, false)
            } else {
                let e = match arc(a.1, b.1) {
                    Some((o, axis, r)) => s.arc(*a, b, o, axis, unit(minus(a.1, o)), r),
                    None => s.line(*a, b),
                };
                edges.insert((a.0, b.0), e);
                (e, true)
            });
        }
        let surface = match axis.and_then(|o| Some((o, arc(at[0].1, at[1].1)?))) {
            Some((o, (_, axis, r))) => s.cylinder(o, axis, unit(cross(axis, n)), r),
            None => s.plane(at[0].1, unit(n), unit(minus(at[1].1, at[0].1))),
        };
        ids.push(s.face(surface, true, &round));
    }
    assert_eq!(shared, edges.len(), "each edge joins two faces");
    s.text(&ids)
}

/// The number of faces of a [`slotted`] block, its slot walls and its slot floor.
pub const SLOTTED: usize = 10;
pub const WALLS: [usize; 2] = [3, 5];
pub const SLOT_FLOOR: usize = 4;

/// A block of 80 x 60 x 25 mm with one slot along Y in the middle of its top, open at both ends.
pub fn slotted(wide: f64, deep: f64) -> String {
    let (w, d, h) = (80.0, 60.0, 25.0);
    let (a, b, z) = ((w - wide) / 2.0, (w + wide) / 2.0, h - deep);
    // The outline in X and Z, counter-clockwise seen from the front (against Y).
    let xz = [
        [0.0, 0.0],
        [w, 0.0],
        [w, h],
        [b, h],
        [b, z],
        [a, z],
        [a, h],
        [0.0, h],
    ];
    let at = |i: usize, y: f64| [xz[i % 8][0], y, xz[i % 8][1]];
    let mut faces: Vec<Vec<P>> = (0..8)
        .map(|i| vec![at(i + 1, 0.0), at(i, 0.0), at(i, d), at(i + 1, d)])
        .collect();
    faces.push((0..8).map(|i| at(i, 0.0)).collect());
    faces.push((0..8).rev().map(|i| at(i, d)).collect());
    solid(&faces, &[])
}

/// A sheet of 2 mm: a floor like an L, with a wall of height `h` on each side of its inside corner. The
/// walls and their bends (inside sharp, outside R2) begin 10 mm away from the corner. Laid flat, both
/// walls fall into the corner: high ones lie on each other there.
pub fn corner_walls(h: f64) -> String {
    let (t, z) = (2.0, 2.0 + h);
    let floor = |z: f64| -> Vec<P> {
        let xy = [
            [0.0, 0.0],
            [100.0, 0.0],
            [100.0, 38.0],
            [48.0, 38.0],
            [38.0, 38.0],
            [38.0, 48.0],
            [38.0, 100.0],
            [0.0, 100.0],
        ];
        xy.map(|q| [q[0], q[1], z]).to_vec()
    };
    let at = |x: f64, yz: &[[f64; 2]]| -> Vec<P> { yz.iter().map(|q| [x, q[0], q[1]]).collect() };
    // The wall along X and what belongs to it; the other wall is its mirror image across X = Y.
    let wide = |y: f64, x: [f64; 2], z: [f64; 2]| -> Vec<P> {
        let xz = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
        xz.map(|q| [q[0], y, q[1]]).to_vec()
    };
    let turned = |mut f: Vec<P>| {
        f.reverse();
        f
    };
    let half: [Vec<P>; 7] = [
        wide(0.0, [0.0, 100.0], [0.0, t]),
        turned(wide(38.0, [38.0, 48.0], [0.0, t])),
        wide(38.0, [48.0, 100.0], [t, z]),
        turned(wide(40.0, [48.0, 100.0], [t, z])),
        vec![
            [48.0, 38.0, z],
            [100.0, 38.0, z],
            [100.0, 40.0, z],
            [48.0, 40.0, z],
        ],
        at(
            100.0,
            &[
                [0.0, 0.0],
                [38.0, 0.0],
                [40.0, t],
                [40.0, z],
                [38.0, z],
                [38.0, t],
                [0.0, t],
            ],
        ),
        at(
            48.0,
            &[[38.0, 0.0], [38.0, t], [38.0, z], [40.0, z], [40.0, t]],
        ),
    ];
    let mut low = floor(0.0);
    low.reverse();
    let mut faces = vec![low, floor(t)];
    let mirror = |p: &P| [p[1], p[0], p[2]];
    for f in &half {
        faces.push(f.clone());
        faces.push(f.iter().rev().map(mirror).collect());
    }
    let own = [
        [100.0, 40.0, t],
        [100.0, 38.0, 0.0],
        [48.0, 38.0, 0.0],
        [48.0, 40.0, t],
    ];
    let bends = [
        Bend {
            o: [0.0, 38.0, t],
            at: own,
        },
        Bend {
            o: [38.0, 0.0, t],
            at: [3, 2, 1, 0].map(|i| mirror(&own[i])),
        },
    ];
    solid(&faces, &bends)
}
