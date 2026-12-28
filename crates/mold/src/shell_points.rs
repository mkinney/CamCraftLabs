//! Points on the surface of a body for the look at a rigid shell (CamCraftLabs#961). `sample` lays a
//! square of points over each triangle, as long as its longest side: a fine round face has
//! thousands of long and thin triangles, and the points of all of them need gigabytes. Here the
//! points follow the shape of the triangle, and only those that stay are held.
//! Provenance: our own geometry.

use machinability::geom::{Mesh, Sample, Tri, V, add, dot, len, scale, sub};
use std::collections::HashMap;
use std::collections::hash_map::Entry;

/// Points on one triangle, not farther apart than `step`, in columns that stand on its longest
/// side, from one end of it to the other. Each has the area of its own piece of the column;
/// together they have the area of the triangle.
fn columns(t: &Tri, step: f64) -> impl Iterator<Item = Sample> {
    let sides = [(t.a, t.b, t.c), (t.b, t.c, t.a), (t.c, t.a, t.b)];
    let long = |s: &(V, V, V)| len(sub(s.1, s.0));
    let first = sides[0];
    let (a, b, top) = sides
        .into_iter()
        .fold(first, |m, s| if long(&s) > long(&m) { s } else { m });
    let (base, up) = (sub(b, a), sub(top, a));
    // Where on the base the top stands, from 0 to 1, and the way up from there.
    let foot = (dot(up, base) / dot(base, base)).clamp(0.0, 1.0);
    let high = sub(up, scale(base, foot));
    let pieces = move |x: f64| (x / step).ceil().max(1.0) as usize;
    // The share of the area before `u` on the base.
    let before = move |u: f64| {
        if u <= foot && foot > 0.0 {
            u * u / foot
        } else {
            1.0 - (1.0 - u).powi(2) / (1.0 - foot).max(f64::MIN_POSITIVE)
        }
    };
    let count = pieces(len(base));
    let (n, face, area) = (t.n, t.face, t.area);
    (0..count).flat_map(move |k| {
        let at = |x: f64| (k as f64 + x) / count as f64;
        let u = at(0.5);
        let share = if u < foot {
            u / foot
        } else {
            (1.0 - u) / (1.0 - foot).max(f64::MIN_POSITIVE)
        };
        let own = pieces(share * len(high));
        let w = area * (before(at(1.0)) - before(at(0.0))) / own as f64;
        let start = add(a, scale(base, u));
        (0..own).map(move |i| Sample {
            p: add(start, scale(high, share * (i as f64 + 0.5) / own as f64)),
            n,
            face,
            w,
        })
    })
}

/// Points on every face, at most one in each cube of side `s` for each face. The point that stays
/// has the area of all those of its cube.
pub fn points(mesh: &Mesh, s: f64) -> Vec<Sample> {
    let mut at: HashMap<(usize, [i64; 3]), usize> = HashMap::new();
    let mut out: Vec<Sample> = Vec::new();
    for p in mesh.tris.iter().flat_map(|t| columns(t, s / 2.0)) {
        let cube = p.p.map(|x| (x / s).floor() as i64);
        match at.entry((p.face, cube)) {
            Entry::Occupied(e) => {
                if let Some(kept) = out.get_mut(*e.get()) {
                    kept.w += p.w;
                }
            }
            Entry::Vacant(e) => {
                e.insert(out.len());
                out.push(p);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use machinability::geom::cross;

    fn tri(a: V, b: V, c: V) -> Tri {
        let x = cross(sub(b, a), sub(c, a));
        Tri {
            a,
            b,
            c,
            n: scale(x, 1.0 / len(x)),
            face: 7,
            area: len(x) / 2.0,
        }
    }

    #[test]
    fn the_columns_cover_a_triangle_and_no_more() {
        // The same triangle from each of its corners.
        let (a, b, c) = ([0.0, 0.0, 5.0], [8.0, 0.0, 5.0], [2.0, 6.0, 5.0]);
        for t in [tri(a, b, c), tri(b, c, a), tri(c, a, b)] {
            let all: Vec<Sample> = columns(&t, 0.25).collect();
            let sum: f64 = all.iter().map(|p| p.w).sum();
            assert!((sum - 24.0).abs() < 1e-9, "{sum}");
            // The middle of the points is the middle of the triangle.
            for (k, want) in [(0, 10.0 / 3.0), (1, 2.0), (2, 5.0)] {
                let mean: f64 = all.iter().map(|p| p.w * p.p[k]).sum::<f64>() / sum;
                assert!((mean - want).abs() < 0.01, "{k}: {mean}, not {want}");
            }
            // Inside: over the base, and under both other sides.
            let inside = |p: &V| p[1] > 0.0 && p[1] < 3.0 * p[0] && p[1] < 8.0 - p[0];
            assert!(all.iter().all(|p| inside(&p.p)));
        }
    }

    #[test]
    fn a_thin_triangle_has_one_row_from_end_to_end() {
        for foot in [0.0, 12.0, 25.0] {
            let t = tri([0.0; 3], [25.0, 0.0, 0.0], [foot, 0.01, 0.0]);
            let all: Vec<f64> = columns(&t, 0.25).map(|p| p.p[0]).collect();
            // The longest side is a little over 25 mm when the top stands at an end.
            assert!((100..=101).contains(&all.len()), "{}", all.len());
            let least = all.iter().copied().fold(f64::MAX, f64::min);
            let most = all.iter().copied().fold(0.0, f64::max);
            assert!(least < 0.13 && most > 24.87, "{least} to {most}");
        }
    }

    #[test]
    fn the_points_that_stay_have_all_of_the_area() {
        let tris = vec![
            tri([0.0; 3], [10.0, 0.0, 0.0], [10.0, 10.0, 0.0]),
            tri([0.0; 3], [10.0, 10.0, 0.0], [0.0, 10.0, 0.0]),
        ];
        let mesh = Mesh {
            tris,
            lo: [0.0; 3],
            hi: [10.0, 10.0, 0.0],
            index: Default::default(),
        };
        let all = points(&mesh, 0.5);
        assert_eq!(all.len(), 400);
        assert!((all.iter().map(|p| p.w).sum::<f64>() - 100.0).abs() < 1e-9);
    }
}
