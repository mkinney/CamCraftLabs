//! Meshed blocks with a rounded lower edge, for the tests of the default parting plane
//! (CamCraftLabs#1071, #1097).
//! Provenance: our own geometry.

use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, cross, len, scale, sub, unit};
use std::f64::consts::{FRAC_PI_2, PI};

/// Adds a face of `triangles` to `b`, and its share of the volume; its id.
pub fn add(b: &mut Brep, kind: &str, triangles: Vec<[V; 3]>) -> usize {
    let id = b.faces.len();
    let (mut sum, mut area) = ([0.0; 3], 0.0);
    for [p, q, r] in &triangles {
        let n = cross(sub(*q, *p), sub(*r, *p));
        area += len(n) / 2.0;
        sum = [sum[0] + n[0], sum[1] + n[1], sum[2] + n[2]];
        b.volume += machinability::geom::dot(*p, cross(*q, *r)) / 6.0;
    }
    b.faces.push(Face {
        id,
        kind: kind.into(),
        area,
        normal: if len(sum) > 1e-6 {
            unit(sum)
        } else {
            [1.0, 0.0, 0.0]
        },
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        tolerance: 1e-7,
        vertices: triangles.iter().flatten().copied().collect(),
        triangles: (0..triangles.len())
            .map(|i| [3 * i, 3 * i + 1, 3 * i + 2])
            .collect(),
    });
    id
}

/// A closed line round Z of `n` points at height `p[1]`: a square of half width `p[0]` for n = 4,
/// else a circle of that radius.
pub fn line(p: [f64; 2], n: usize) -> Vec<V> {
    let r = if n == 4 { p[0] * 2f64.sqrt() } else { p[0] };
    (0..n)
        .map(|i| {
            let a = 2.0 * PI * (i as f64 + 0.5) / n as f64;
            [r * a.cos(), r * a.sin(), p[1]]
        })
        .collect()
}

/// The band from `low` to `high`, facing away from the axis; one list of triangles a side.
pub fn band(low: &[V], high: &[V]) -> Vec<Vec<[V; 3]>> {
    let n = low.len();
    (0..n)
        .map(|i| {
            let j = (i + 1) % n;
            vec![[low[i], low[j], high[j]], [low[i], high[j], high[i]]]
        })
        .collect()
}

/// The arc steps of a lower-edge rounding.
pub const STEPS: usize = 8;

/// A 40 x 40 x 20 mm block with its lower edges rounded by `r` and, unless `hole` is empty, a
/// square hole through it whose side runs through the points of `hole` (half width, height), from
/// the bottom to the top; when the last half width is 0 it is a recess with a floor there. The
/// first four faces are the roundings.
pub fn block(r: f64, hole: &[[f64; 2]]) -> Brep {
    cut_block(r, hole, "cylinder", &[])
}

/// [`block`] with each rounding cut into faces of the kind `kind`, one above the other, after the
/// arc steps `cuts` (of [`STEPS`]). The lowest four are the first faces, then the next four.
pub fn cut_block(r: f64, hole: &[[f64; 2]], kind: &str, cuts: &[usize]) -> Brep {
    let mut b = Brep {
        volume: 0.0,
        faces: vec![],
        edges: vec![],
    };
    let arc = |i: usize| {
        let a = FRAC_PI_2 * i as f64 / STEPS as f64;
        line([20.0 - r + r * a.sin(), r * (1.0 - a.cos())], 4)
    };
    // The faces of each level from the rounding up to the walls, with the line under them.
    let mut levels: Vec<(Vec<V>, Vec<usize>)> = vec![];
    let ends: Vec<usize> = cuts.iter().copied().chain([STEPS]).collect();
    let mut from = 0;
    for to in ends {
        let mut sides = vec![Vec::new(); 4];
        for i in from..to {
            for (side, t) in sides.iter_mut().zip(band(&arc(i), &arc(i + 1))) {
                side.extend(t);
            }
        }
        let ids: Vec<usize> = sides.into_iter().map(|t| add(&mut b, kind, t)).collect();
        for id in &ids {
            b.faces[*id].concave = Some(false);
        }
        levels.push((arc(from), ids));
        from = to;
    }
    let (low, high) = (line([20.0, r], 4), line([20.0, 20.0], 4));
    let walls = band(&low, &high)
        .into_iter()
        .map(|t| add(&mut b, "plane", t))
        .collect::<Vec<_>>();
    levels.push((low, walls));
    let ends = match hole {
        [first, .., last] if last[0] > 0.0 => [*first, *last],
        [first, ..] => [*first, [0.0, 20.0]],
        _ => [[0.0, 0.0], [0.0, 20.0]],
    };
    for p in hole.windows(2) {
        for t in band(&line(p[1], 4), &line(p[0], 4)) {
            add(&mut b, "plane", t);
        }
    }
    let bottom = band(&line(ends[0], 4), &arc(0)).concat();
    let bottom = add(&mut b, "plane", bottom);
    let top = band(&high, &line(ends[1], 4)).concat();
    add(&mut b, "plane", top);
    let mut under = vec![bottom; 4];
    for (l, ids) in levels {
        for k in 0..4 {
            let (p, q) = (l[k], l[(k + 1) % 4]);
            let mid = scale([p[0] + q[0], p[1] + q[1], p[2] + q[2]], 0.5);
            b.edges.push(Edge {
                faces: vec![under[k], ids[k]],
                line: true,
                a: p,
                b: q,
                mid,
                normals: None,
            });
        }
        under = ids;
    }
    assert!(b.volume > 0.0, "the part is inside out");
    b
}
