//! Where two parallel faces lie opposite each other (CamCraftLabs#1084): the area that both have, from
//! their triangles. The box round it is mostly air for the top of two crossed ribs.
//! Provenance: our own geometry; a triangle is cut along the three sides of the other one.

use crate::brep::Face;
use crate::geom::{V, dot};
use crate::sizes::turn;

type P = [f64; 2];

/// The area that two faces have in common, seen square to them.
#[derive(Debug, Clone)]
pub struct Overlap {
    pub area: f64,
    /// The box round it, along the jaws and along the tool. Empty (0 to 0) when there is none.
    pub along: [f64; 2],
    pub up: [f64; 2],
    /// What it covers along the jaws, no higher than the level that it was asked for.
    pub low: Vec<[f64; 2]>,
}

/// The overlap of `a` and `b` in the plane of `along` and `up`; `level` is the height of `low`.
pub fn overlap(a: &Face, b: &Face, (along, up): (V, V), level: f64) -> Overlap {
    let (one, two) = (triangles(a, along, up), triangles(b, along, up));
    let (mut area, mut low) = (0.0, Vec::new());
    let mut ends = [[f64::MAX, f64::MIN]; 2];
    for (s, box_s) in &one {
        for (t, box_t) in &two {
            let apart = |k: usize| box_s[k][0] >= box_t[k][1] || box_t[k][0] >= box_s[k][1];
            if apart(0) || apart(1) {
                continue;
            }
            let both = (0..3).fold(s.to_vec(), |p, i| cut(&p, t[i], t[(i + 1) % 3]));
            let size = twice_area(&both) / 2.0;
            if size <= 0.0 {
                continue;
            }
            area += size;
            for (k, end) in ends.iter_mut().enumerate() {
                let [lo, hi] = range(&both, k);
                *end = [end[0].min(lo), end[1].max(hi)];
            }
            // Below a line that runs from right to left at the level.
            let under = cut(&both, [1.0, level], [0.0, level]);
            if under.len() > 2 {
                low.push(range(&under, 0));
            }
        }
    }
    let [along, up] = if area > 0.0 { ends } else { [[0.0; 2]; 2] };
    Overlap {
        area,
        along,
        up,
        low,
    }
}

/// The triangles of a face in the plane of `u` and `v`, counterclockwise, each with its box.
fn triangles(f: &Face, u: V, v: V) -> Vec<([P; 3], [P; 2])> {
    let at = |i: usize| f.vertices.get(i).map(|q| [dot(*q, u), dot(*q, v)]);
    let flat = |t: &[usize; 3]| {
        let mut t = [at(t[0])?, at(t[1])?, at(t[2])?];
        if turn(t[0], t[1], t[2]) < 0.0 {
            t.swap(1, 2);
        }
        Some((t, [range(&t, 0), range(&t, 1)]))
    };
    f.triangles.iter().filter_map(flat).collect()
}

fn range(p: &[P], k: usize) -> P {
    p.iter().fold([f64::MAX, f64::MIN], |[lo, hi], q| {
        [lo.min(q[k]), hi.max(q[k])]
    })
}

/// The part of the convex polygon `p` left of the line from `a` to `b`.
fn cut(p: &[P], a: P, b: P) -> Vec<P> {
    let mut out = Vec::with_capacity(p.len() + 1);
    for (i, q) in p.iter().enumerate() {
        let r = p[(i + 1) % p.len()];
        let (s, t) = (turn(a, b, *q), turn(a, b, r));
        if s >= 0.0 {
            out.push(*q);
        }
        if (s > 0.0 && t < 0.0) || (s < 0.0 && t > 0.0) {
            let k = s / (s - t);
            out.push([q[0] + k * (r[0] - q[0]), q[1] + k * (r[1] - q[1])]);
        }
    }
    out
}

fn twice_area(p: &[P]) -> f64 {
    (2..p.len()).map(|i| turn(p[0], p[i - 1], p[i])).sum()
}
