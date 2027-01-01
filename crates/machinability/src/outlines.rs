//! Where the shadow of a surface may end, as a drill sees it (CamCraftLabs#1617, drill_room.rs): the
//! lines of the mesh for the edges and folds of each face, and which of them are metal for sure.
//! Provenance: our own geometry on the mesh; no published rule.

use crate::disc::{self, Solid};
use crate::geom::{Tri, V, dot, len, scale, sub};
use std::collections::{BTreeMap, HashMap};

/// The sine of the largest turn between two lines of the mesh of one round edge: a little more than
/// the 0.3 rad of the readers (our own bound).
pub const GENTLE: f64 = 0.4;
/// Lengths below this are rounding, in mm.
const NONE: f64 = 1e-7;

/// A triangle of the mesh and its corners as seen along the direction.
pub type Seen3<'a> = (&'a Tri, [Solid; 3]);

/// An edge of the mesh where the shadow of a surface may end.
#[derive(Debug, Clone, Copy)]
pub struct Outline {
    pub face: usize,
    /// In such an order that the shadow lies to the left, unless the surface is seen edge-on.
    pub ends: [Solid; 2],
    pub edge_on: bool,
    /// Two triangles of the face meet here: no edge of the face.
    pub fold: bool,
}

impl Outline {
    /// Its length as seen.
    pub fn long(&self) -> f64 {
        apart(self.ends[0], self.ends[1])
    }
}

/// How far apart two points are seen.
fn apart(a: Solid, b: Solid) -> f64 {
    (b.at[0] - a.at[0]).hypot(b.at[1] - a.at[1])
}

/// The point in space of a corner, in the axes of the look.
pub fn place(p: Solid) -> V {
    [p.at[0], p.at[1], p.level]
}

/// The same for two points that differ by rounding only: the mesh works out a point on the seam of a
/// face once from each side, and a file rounds. The step, 6e-6 mm, is no round number, so that the
/// sizes of a design do not lie half way between two.
pub fn spot(p: V) -> [i64; 3] {
    p.map(|x| (x * 1.618_034e5).round() as i64)
}

/// The points `all`, with the same numbers for those that differ by rounding only. Two of them can
/// lie on both sides of a step of [`spot`], and then only a part of a seam would be found twice.
pub fn welded(all: &[V]) -> Vec<V> {
    let mut first: HashMap<[i64; 3], V> = HashMap::with_capacity(all.len());
    let mut weld = |p: &V| {
        let beside = |k: i32| {
            // Each corner of a small box round the point.
            let to = |axis: i32| if k >> axis & 1 == 0 { -NONE } else { NONE };
            spot([p[0] + to(0), p[1] + to(1), p[2] + to(2)])
        };
        let known = (0..8).find_map(|k| first.get(&beside(k)).copied());
        known.unwrap_or_else(|| {
            first.insert(spot(*p), *p);
            *p
        })
    };
    all.iter().map(&mut weld).collect()
}

/// The edges of `near` where the shadow of the surface may end: the edge of a face, or a fold where
/// both triangles lie on one side of it. Pieces of one straight line are one edge: the mesh of a
/// face that is `curved`, by its number, puts points on the straight lines of its edges, and those
/// are no points of the part.
pub fn outlines(near: &[Seen3], curved: &[bool]) -> Vec<Outline> {
    // The sides on which the triangles of an edge lie: how many, the first two, and the widest.
    let mut edges: HashMap<_, (usize, [f64; 2], f64, [Solid; 2])> =
        HashMap::with_capacity(2 * near.len());
    for (t, c) in near {
        let p = [spot(t.a), spot(t.b), spot(t.c)];
        for i in 0..3 {
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            // One order for the two triangles of an edge, so that the sides compare.
            let (i, j) = if p[i] <= p[j] { (i, j) } else { (j, i) };
            let side = disc::side(c[i].at, c[j].at, c[k].at);
            let (n, first, most, _) =
                edges
                    .entry((t.face, p[i], p[j]))
                    .or_insert((0, [0.0; 2], 0.0, [c[i], c[j]]));
            if let Some(x) = first.get_mut(*n) {
                *x = side;
            }
            *n += 1;
            if side.abs() > most.abs() {
                *most = side;
            }
        }
    }
    let mut all = Vec::new();
    let mut kinds: BTreeMap<(usize, bool, bool), Vec<[V; 2]>> = BTreeMap::new();
    for ((face, ..), (n, [x, y], most, [a, b])) in edges {
        // A triangle that is seen edge-on lies on no side: rounding must not say that it does.
        let none = NONE * apart(a, b).max(NONE);
        if n == 2 && x.abs().min(y.abs()) > none && x * y < 0.0 {
            continue;
        }
        let fold = n > 1;
        let ends = if most < 0.0 { [b, a] } else { [a, b] };
        let edge_on = most.abs() <= none;
        if curved.get(face) == Some(&true) {
            let same = kinds.entry((face, edge_on, fold)).or_default();
            same.push(ends.map(place));
        } else {
            all.push(Outline {
                face,
                ends,
                edge_on,
                fold,
            });
        }
    }
    let solid = |p: V| Solid {
        at: [p[0], p[1]],
        level: p[2],
    };
    for ((face, edge_on, fold), lines) in kinds {
        all.extend(joined(&lines).into_iter().map(|l| Outline {
            face,
            ends: l.map(solid),
            edge_on,
            fold,
        }));
    }
    all
}

/// The lines `lines` with each run of pieces of one straight line joined, in the order of the ends
/// of its first piece.
pub fn joined(lines: &[[V; 2]]) -> Vec<[V; 2]> {
    let mut at: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
    for (i, l) in lines.iter().enumerate() {
        for p in l {
            at.entry(spot(*p)).or_default().push(i);
        }
    }
    // The piece that goes straight on after the piece `i`, which comes from `from` to `p`, and the
    // far end of it.
    let next = |i: usize, from: V, p: V| {
        let [a, b] = at.get(&spot(p))?[..] else {
            return None;
        };
        let j = if a == i { b } else { a };
        let [q0, q1] = *lines.get(j)?;
        let q = if spot(q0) == spot(p) { q1 } else { q0 };
        let (to, on) = (sub(q, from), sub(p, from));
        let t = dot(on, to) / dot(to, to);
        let straight = t > 0.0 && t < 1.0 && len(sub(on, scale(to, t))) < NONE;
        (i != j && straight).then_some((j, q))
    };
    let mut done = vec![false; lines.len()];
    let mut out = Vec::new();
    for (i, [a, b]) in lines.iter().enumerate() {
        if done[i] {
            continue;
        }
        done[i] = true;
        let mut far = |mut from: V, mut to: V| {
            let mut k = i;
            while let Some((j, q)) = next(k, from, to).filter(|(j, _)| !done[*j]) {
                done[j] = true;
                (k, from, to) = (j, to, q);
            }
            to
        };
        let end = far(*a, *b);
        out.push([far(*b, *a), end]);
    }
    out
}

/// True when the point `p` lies within `same` of the line from `a` to `b`, in space.
pub fn on_line(p: Solid, [a, b]: [Solid; 2], same: f64) -> bool {
    let (p, a, b) = (place(p), place(a), place(b));
    let (ab, ap) = (sub(b, a), sub(p, a));
    let long = dot(ab, ab);
    let t = if long > 0.0 {
        (dot(ap, ab) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    len(sub(ap, scale(ab, t))) < same
}

/// True when the shadow bulges out at the outline `o`: its neighbours in `all` turn to the side of
/// the shadow, one of them as gently as a round edge does. The line itself is then on metal.
pub fn bulges(o: &Outline, all: &[Outline]) -> bool {
    if o.edge_on {
        return false;
    }
    let [p, q] = o.ends;
    let (mut left, mut gentle) = (true, false);
    let mut turn = |from: Solid, far: Solid| {
        let side = disc::side(p.at, q.at, far.at) / o.long();
        left &= side > -NONE;
        let sin = side / apart(from, far);
        gentle |= side > NONE && sin < GENTLE;
    };
    for x in all.iter().filter(|x| x.face == o.face && !x.edge_on) {
        if spot(place(x.ends[1])) == spot(place(p)) {
            turn(p, x.ends[0]);
        }
        if spot(place(x.ends[0])) == spot(place(q)) {
            turn(q, x.ends[1]);
        }
    }
    left && gentle
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_of_a_line_are_one_and_a_bend_stays() {
        let p = |x: f64, y: f64| [x, y, 0.0];
        let lines = [
            [p(1.0, 0.0), p(2.0, 0.0)],
            [p(2.0, 0.0), p(4.0, 0.0)],
            [p(0.0, 0.0), p(1.0, 0.0)],
            [p(4.0, 0.0), p(5.0, 1e-3)],
        ];
        let out = joined(&lines);
        let want = vec![[p(0.0, 0.0), p(4.0, 0.0)], [p(4.0, 0.0), p(5.0, 1e-3)]];
        assert_eq!(out, want);
    }

    /// A step of `spot` lies at half of its length.
    #[test]
    fn points_on_both_sides_of_a_step_are_one() {
        let half = 0.5 / 1.618_034e5;
        let (a, b) = ([half - 1e-11, 1.0, 2.0], [half + 1e-11, 1.0, 2.0]);
        assert_ne!(spot(a), spot(b));
        assert_eq!(welded(&[a, b]), vec![a, a]);
        let far = [half + 1e-3, 1.0, 2.0];
        assert_eq!(welded(&[a, far]), vec![a, far]);
    }

    /// The sides of a shadow on a round of R10 in steps of 0.2 rad, and on a hole of it.
    #[test]
    fn a_disc_bulges_and_a_hole_does_not() {
        let at = |i: i32| {
            let (sin, cos) = (0.2 * f64::from(i)).sin_cos();
            Solid {
                at: [10.0 * cos, 10.0 * sin],
                level: 0.0,
            }
        };
        let side = |i: i32, turn: bool| Outline {
            face: 0,
            ends: if turn {
                [at(i + 1), at(i)]
            } else {
                [at(i), at(i + 1)]
            },
            edge_on: false,
            fold: false,
        };
        for (hole, want) in [(false, true), (true, false)] {
            let all: Vec<Outline> = (0..3).map(|i| side(i, hole)).collect();
            assert_eq!(bulges(&all[1], &all), want);
        }
    }
}
