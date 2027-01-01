//! Parts built in the tests from boxes that touch or overlap (CamCraftLabs#1084): L and T plates,
//! ribs, brackets, steps. The boxes are cut into the cells of one grid, and the open sides of the
//! cells that lie in one plane and touch become one face. All sizes in mm.
#![allow(dead_code)]

use super::shapes::Shape;
use machinability::brep::Brep;
use machinability::geom::V;
use std::collections::BTreeSet;

/// Two opposite corners of a box, the lower one first.
pub type Box3 = [V; 2];

/// A box `x` by `y` by `h` with its middle at (`cx`, `cy`), standing on `z`.
pub fn at((x, y, h): (f64, f64, f64), (cx, cy, z): (f64, f64, f64)) -> Box3 {
    let low = [cx - x / 2.0, cy - y / 2.0, z];
    [low, [low[0] + x, low[1] + y, z + h]]
}

/// A block of `size` with its lowest corner at the origin, without the boxes `cut`.
pub fn without(size: V, cut: &[Box3]) -> Brep {
    let lines: [Vec<f64>; 3] = std::array::from_fn(|k| {
        let mut x: Vec<f64> = cut.iter().flat_map(|b| [b[0][k], b[1][k]]).collect();
        x.extend([0.0, size[k]]);
        x.sort_by(f64::total_cmp);
        x.dedup();
        x
    });
    let mut left: Vec<Box3> = Vec::new();
    for x in lines[0].windows(2) {
        for y in lines[1].windows(2) {
            for z in lines[2].windows(2) {
                let (lo, hi) = ([x[0], y[0], z[0]], [x[1], y[1], z[1]]);
                let within = |b: &Box3| (0..3).all(|k| b[0][k] <= lo[k] && hi[k] <= b[1][k]);
                if !cut.iter().any(within) {
                    left.push([lo, hi]);
                }
            }
        }
    }
    joined(&left)
}

/// The part that the boxes make together.
pub fn joined(boxes: &[Box3]) -> Brep {
    let lines: [Vec<f64>; 3] = std::array::from_fn(|k| {
        let mut x: Vec<f64> = boxes.iter().flat_map(|b| [b[0][k], b[1][k]]).collect();
        x.sort_by(f64::total_cmp);
        x.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        x
    });
    let full = |c: [i64; 3]| {
        let mid = |k: usize| {
            let i = usize::try_from(c[k]).ok()?;
            Some((lines[k].get(i)? + lines[k].get(i + 1)?) / 2.0)
        };
        let (Some(x), Some(y), Some(z)) = (mid(0), mid(1), mid(2)) else {
            return false;
        };
        let within = |b: &Box3| (0..3).all(|k| b[0][k] < [x, y, z][k] && [x, y, z][k] < b[1][k]);
        boxes.iter().any(within)
    };
    let step = |mut c: [i64; 3], k: usize, by: i64| {
        c[k] += by;
        c
    };
    let mut s = Shape::default();
    for k in 0..3 {
        let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        for sign in [-1, 1] {
            let n = lines.each_ref().map(|x| x.len() as i64 - 1);
            let cells = (0..n[0])
                .flat_map(|a| (0..n[1]).flat_map(move |b| (0..n[2]).map(move |c| [a, b, c])));
            let mut open: BTreeSet<[i64; 3]> = cells
                .filter(|c| full(*c) && !full(step(*c, k, sign)))
                .collect();
            while let Some(first) = open.pop_first() {
                let (mut face, mut next) = (Vec::new(), vec![first]);
                while let Some(c) = next.pop() {
                    face.push(c);
                    for (k, by) in [(i, -1), (i, 1), (j, -1), (j, 1)] {
                        next.extend(open.take(&step(c, k, by)));
                    }
                }
                let quad = |c: &[i64; 3]| {
                    let corner = |a: i64, b: i64| {
                        let mut p = [0.0; 3];
                        p[k] = lines[k][(c[k] + i64::from(sign > 0)) as usize];
                        p[i] = lines[i][(c[i] + a) as usize];
                        p[j] = lines[j][(c[j] + b) as usize];
                        p
                    };
                    let mut q = vec![corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)];
                    if sign < 0 {
                        q.reverse();
                    }
                    q
                };
                let mut normal = [0.0; 3];
                normal[k] = sign as f64;
                s.plane(normal, face.iter().map(quad).collect());
            }
        }
    }
    s.done()
}
