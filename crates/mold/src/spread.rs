//! Samples of a surface that stay on the part when it moves or turns (CamCraftLabs#967).
//! Provenance: our own geometry; no outside source.

use crate::sample::dist;
use machinability::geom::{Mesh, Sample, Tri, V, add, dot, scale, sub};
use std::collections::BTreeMap;

/// Two samples of one face are at least this share of the spacing apart (our own choice: the
/// fluted cup of CamCraftLabs#966 gives the same rows from 0.92 to 0.97, and its 16 flutes are one
/// row from 0.8 to 1.05).
const SPREAD: f64 = 0.95;
/// The samples are picked from points this many times nearer to each other than the spacing. With
/// points only two times nearer, the measured step differs too much from flute to flute.
const FINER: f64 = 4.0;
/// Lengths this near to each other are equal: the rounding of a turned part decides nothing.
const SAME: f64 = 1e-9;

/// Rows of points at most `step` mm apart on a triangle, along its longest side, each as (start,
/// way from one point to the next, number of points). A long thin triangle gets as many points
/// for its area as a square one, and the first corner does not count.
fn rows(t: &Tri, step: f64) -> Vec<(V, V, usize)> {
    let sides = [(t.a, t.b, t.c), (t.b, t.c, t.a), (t.c, t.a, t.b)];
    let mut long = sides[0];
    for s in &sides[1..] {
        if dist(s.0, s.1) > dist(long.0, long.1) * (1.0 + SAME) {
            long = *s;
        }
    }
    // The rows start at the end next to the shorter of the other two sides.
    let (mut p, mut q, top) = long;
    if dist(q, top) < dist(p, top) * (1.0 - SAME) {
        (p, q) = (q, p);
    }
    let count = |l: f64| ((l / step * (1.0 - SAME)).ceil() as usize).max(1);
    let base = dist(p, q);
    if base <= 0.0 {
        return Vec::new();
    }
    let rows = count(2.0 * t.area / base);
    let row = |r: usize| {
        let up = (r as f64 + 0.5) / rows as f64;
        let from = add(p, scale(sub(top, p), up));
        let to = add(q, scale(sub(top, q), up));
        let n = count(dist(from, to));
        let way = scale(sub(to, from), 1.0 / n as f64);
        (add(from, scale(way, 0.5)), way, n)
    };
    (0..rows).map(row).collect()
}

/// Samples of every face about `s` mm apart. Only the distances between the points count, so a
/// part that is moved or turned keeps its samples, and the copies of a face get samples alike; the
/// cubes of `sample::samples` stand still in the world, and cut every copy in another way.
pub(crate) fn samples_spread(mesh: &Mesh, s: f64) -> Vec<Sample> {
    let apart = s * SPREAD;
    let least = (apart * (1.0 - SAME)).powi(2);
    // Cells twice as wide as that: a ball about a point touches two of them in each direction.
    let cell = |x: f64| (x / (2.0 * apart)).floor() as i64;
    let mut kept: BTreeMap<(usize, i64, i64, i64), Vec<V>> = BTreeMap::new();
    let mut out: Vec<Sample> = Vec::new();
    for t in &mesh.tris {
        let rows = rows(t, s / FINER);
        let w = t.area / rows.iter().map(|r| r.2).sum::<usize>().max(1) as f64;
        for (from, way, n) in rows {
            let long = dot(way, way).sqrt();
            let mut k = 0;
            while k < n {
                let p = add(from, scale(way, k as f64));
                let (lo, hi) = (p.map(|x| cell(x - apart)), p.map(|x| cell(x + apart)));
                let mut near = None;
                for (x, y) in [
                    (lo[0], lo[1]),
                    (hi[0], lo[1]),
                    (lo[0], hi[1]),
                    (hi[0], hi[1]),
                ] {
                    for (_, c) in kept.range((t.face, x, y, lo[2])..=(t.face, x, y, hi[2])) {
                        for q in c {
                            let v = sub(p, *q);
                            if dot(v, v) < least {
                                near = Some(*q);
                            }
                        }
                    }
                    if near.is_some() {
                        break;
                    }
                }
                let q = near.unwrap_or(p);
                if near.is_none() {
                    let [x, y, z] = p.map(cell);
                    kept.entry((t.face, x, y, z)).or_default().push(p);
                    out.push(Sample {
                        p,
                        n: t.n,
                        face: t.face,
                        w,
                    });
                }
                // The next points of the row are too near to `q` as well, up to where the row
                // leaves the ball about it.
                let v = sub(p, q);
                let along = if long > 0.0 { dot(v, way) / long } else { 0.0 };
                let leaves = (along * along - dot(v, v) + least).max(0.0).sqrt() - along;
                k += ((leaves / long.max(f64::MIN_POSITIVE) * (1.0 - SAME)) as usize).max(1);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use machinability::geom::{cross, len, unit};

    /// A flat strip in two triangles, its corners taken from `first` on, through `place`.
    fn strip(first: usize, place: impl Fn(V) -> V) -> Mesh {
        let q = [[0.0, 0.0], [0.9, 0.0], [0.9, 70.0], [0.0, 70.0]].map(|[x, y]| place([x, y, 0.0]));
        let tri = |c: [V; 3]| {
            let [a, b, c] = [0, 1, 2].map(|k| c[(k + first) % 3]);
            let n = cross(sub(b, a), sub(c, a));
            Tri {
                a,
                b,
                c,
                n: unit(n),
                face: 0,
                area: len(n) / 2.0,
            }
        };
        Mesh {
            tris: vec![tri([q[0], q[1], q[2]]), tri([q[0], q[2], q[3]])],
            ..Mesh::default()
        }
    }

    #[test]
    fn a_part_that_moves_turns_or_starts_at_another_corner_keeps_its_samples() {
        let (s, c) = 0.6f64.sin_cos();
        let place = |p: V| {
            [
                c * p[0] - s * p[1] + 2.0,
                s * p[0] + c * p[1] - 0.7,
                p[2] + 5.3,
            ]
        };
        let want = samples_spread(&strip(0, |p| p), 1.1);
        assert!(want.len() > 60, "{}", want.len());
        for first in 0..3 {
            let got = samples_spread(&strip(first, place), 1.1);
            assert_eq!(got.len(), want.len());
            for (g, w) in got.iter().zip(&want) {
                assert!(dist(g.p, place(w.p)) < 1e-9);
            }
        }
    }

    #[test]
    fn the_samples_are_no_nearer_than_the_spread_and_leave_no_gap() {
        let mesh = strip(0, |p| [p[0] * 30.0, p[1], p[2]]);
        let all = samples_spread(&mesh, 2.0);
        for (i, a) in all.iter().enumerate() {
            assert!(all[..i].iter().all(|b| dist(a.p, b.p) > 1.899));
        }
        for t in &mesh.tris {
            for (from, way, n) in rows(t, 0.5) {
                for k in 0..n {
                    let p = add(from, scale(way, k as f64));
                    assert!(all.iter().any(|a| dist(a.p, p) < 1.9));
                }
            }
        }
    }
}
