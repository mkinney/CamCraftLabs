//! Where two parallel faces lie opposite each other (CamCraftLabs#1084): the area that both have, from
//! their triangles, and how much material there is between them. The box round it is mostly air for
//! the top of two crossed ribs; between two thin walls of a tray there is mostly air.
//! Provenance: our own geometry; a triangle is cut along the three sides of the other one.

use crate::brep::{Brep, Face};
use crate::geom::{V, cross, dot, sub};
use crate::sizes::turn;

type P = [f64; 2];
/// Positions within this (mm) count as the same.
const TOL: f64 = 1e-3;
/// Twice the area (mm²) of a piece that is only rounding.
const SPECK: f64 = 1e-9;

/// The area that two faces have in common, seen square to them.
#[derive(Debug, Clone)]
pub struct Overlap {
    pub area: f64,
    /// The box round it, along the jaws and along the tool. Empty (0 to 0) when there is none.
    pub along: [f64; 2],
    pub up: [f64; 2],
    /// What it covers along the jaws, no higher than the level that it was asked for.
    pub low: Vec<[f64; 2]>,
    /// The convex pieces that it is made of.
    pieces: Vec<Vec<P>>,
}

/// How much of the way between two faces is material, over the area that they share.
#[derive(Debug, Clone, Copy, Default)]
pub struct Between {
    /// The volume that is not material.
    pub air: f64,
    /// The area with material all the way from the one to the other.
    pub unbroken: f64,
}

impl Overlap {
    /// What lies between the two faces, at the two `ends` along their normal, the lower one first;
    /// `along` is that normal x `up`. A line from one to the other is in the material, but for each
    /// stretch from a face where it leaves the part to the next where it enters.
    pub fn between(&self, brep: &Brep, (along, up): (V, V), ends: P) -> Between {
        let normal = cross(up, along);
        let (mut air, mut left) = (0.0, self.pieces.clone());
        let around = [self.along, self.up];
        for f in &brep.faces {
            for t in &f.triangles {
                let [Some(a), Some(b), Some(c)] = t.map(|i| f.vertices.get(i)) else {
                    continue;
                };
                let depth = [a, b, c].map(|q| dot(*q, normal));
                let on = |end: f64| depth.iter().all(|x| (x - end).abs() < TOL);
                // More than 0: the line leaves the part here.
                let out = dot(cross(sub(*b, *a), sub(*c, *a)), normal);
                if out.abs() < 1e-9 || on(ends[0]) || on(ends[1]) {
                    continue;
                }
                let mut flat = [a, b, c].map(|q| [dot(*q, along), dot(*q, up)]);
                let beside = |k: usize| {
                    let [lo, hi] = range(&flat, k);
                    lo >= around[k][1] || hi <= around[k][0]
                };
                if beside(0) || beside(1) {
                    continue;
                }
                let mut deep = depth.map(|x| x - ends[0]);
                if turn(flat[0], flat[1], flat[2]) < 0.0 {
                    flat.swap(1, 2);
                    deep.swap(1, 2);
                }
                let under: f64 = self.pieces.iter().map(|p| volume(p, &flat, deep)).sum();
                air -= out.signum() * under;
                if out > 0.0 {
                    left = left.into_iter().flat_map(|p| without(p, &flat)).collect();
                }
            }
        }
        Between {
            air: air.clamp(0.0, self.area * (ends[1] - ends[0])),
            unbroken: left.iter().map(|p| twice_area(p) / 2.0).sum(),
        }
    }
}

/// The boxes round two convex polygons do not meet.
fn apart(p: &[P], q: &[P]) -> bool {
    (0..2).any(|k| {
        let (one, two) = (range(p, k), range(q, k));
        one[0] >= two[1] || two[0] >= one[1]
    })
}

/// The volume under the triangle `t`, at the heights `h` of its corners, over the convex polygon `p`.
fn volume(p: &[P], t: &[P; 3], h: [f64; 3]) -> f64 {
    let all = twice_area(t);
    if all <= 0.0 || apart(p, t) {
        return 0.0;
    }
    let both = (0..3).fold(p.to_vec(), |p, i| cut(&p, t[i], t[(i + 1) % 3]));
    let height = |q: P| {
        let share = |i: usize| turn(t[(i + 1) % 3], t[(i + 2) % 3], q) / all;
        (0..3).map(|i| share(i) * h[i]).sum::<f64>()
    };
    // The height is linear, so over each triangle of the piece it is the mean of the corners.
    let slice = |i: usize| {
        let c = [both[0], both[i - 1], both[i]];
        turn(c[0], c[1], c[2]) / 2.0 * c.map(height).iter().sum::<f64>() / 3.0
    };
    (2..both.len()).map(slice).sum()
}

/// The convex polygon `p` without the triangle `t`: convex pieces, at most one beyond each side of `t`.
fn without(p: Vec<P>, t: &[P; 3]) -> Vec<Vec<P>> {
    if apart(&p, t) {
        return vec![p];
    }
    let (mut inside, mut out) = (p, Vec::new());
    for i in 0..3 {
        let (a, b) = (t[i], t[(i + 1) % 3]);
        let beyond = cut(&inside, b, a);
        if twice_area(&beyond) > SPECK {
            out.push(beyond);
        }
        inside = cut(&inside, a, b);
    }
    out
}

/// The overlap of `a` and `b` in the plane of `along` and `up`; `level` is the height of `low`.
pub fn overlap(a: &Face, b: &Face, (along, up): (V, V), level: f64) -> Overlap {
    let (one, two) = (triangles(a, along, up), triangles(b, along, up));
    let (mut area, mut low, mut pieces) = (0.0, Vec::new(), Vec::new());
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
            pieces.push(both);
        }
    }
    let [along, up] = if area > 0.0 { ends } else { [[0.0; 2]; 2] };
    Overlap {
        area,
        along,
        up,
        low,
        pieces,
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
