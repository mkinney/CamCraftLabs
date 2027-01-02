//! One cone that the file writes in several faces (CamCraftLabs#1651): which faces belong together,
//! and the width and the length of what they cover, measured on the joined faces. For the same surface
//! covered, the number of the faces, their order and the place of the seams do not change the size.
//! Only faces found as chamfers come here: a narrow ring can be missed (CamCraftLabs#1735).
//! Provenance: our own geometry on the corners of the mesh: a linear least squares fit of a circle,
//! and the turn of the surface about the axis of the cone at one height.

use crate::brep::{Brep, Face};
use crate::cones::ANGLE_TOL;
use crate::edgegeo::{Chamfer, MAX_CHAMFER_WIDTH, smooth};
use crate::geom::{V, dot, sub, unit};
use crate::sizes::square_to;
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};

/// Corners of the mesh this near to one cone lie on it, in mm (our own bound): a size off by less
/// than this does not show in a report, which gives tenths.
const ON: f64 = 0.01;
/// A corner that the mesh sets on one of its chords lies inside the cone, by at most this share of
/// the radius: a step of 20 degrees, more than our readers take, gives 0.015.
const CHORD: f64 = 0.02;
/// The joined faces are measured at this many heights (our own number): where the turn jumps at a
/// seam, the mean is off by less than 1 / 500 of the jump.
const HEIGHTS: usize = 500;
/// The corners of the cone are sought in at most this many rounds (our own number); each one leaves
/// out at least one corner and takes a good part off the spread.
const ROUNDS: usize = 60;
/// A turn smaller than this, in radians, is none.
const NO_TURN: f64 = 1e-6;

/// The chamfers of a part in groups, one for each cone. This is the one place where faces get
/// together, by one rule: they are joined over seams, and they all lie on the same cone
/// ([`one_cone`]). A seam alone proves nothing, as two cones can touch along a line. Any other face
/// is a group of its own, unchanged. The faces of a group get the axis of their cone.
pub(crate) fn groups(brep: &Brep, cs: Vec<Chamfer>, dirs: &[V]) -> Vec<Vec<Chamfer>> {
    let cones: HashMap<usize, V> = cs.iter().filter_map(|c| Some((c.face, c.axis?))).collect();
    let mut next: HashMap<usize, Vec<usize>> = HashMap::new();
    for e in brep.edges.iter().filter(|e| smooth(e)) {
        if let [a, b] = e.faces[..]
            && a != b
            && cones.contains_key(&a)
            && cones.contains_key(&b)
        {
            next.entry(a).or_default().push(b);
            next.entry(b).or_default().push(a);
        }
    }
    let axis_of = |faces: &[usize]| {
        let own = faces.iter().filter_map(|f| cones.get(f));
        let mut axes: Vec<V> = Vec::new();
        for a in own.chain(dirs) {
            if !axes.iter().any(|b| dot(*a, *b).abs() > 1.0 - 1e-12) {
                axes.push(*a);
            }
        }
        axes.into_iter().find(|a| one_cone(brep, faces, *a))
    };
    let mut left = cs;
    let mut out = Vec::new();
    while let Some(first) = left.first().map(|c| c.face) {
        let free = |f: usize| left.iter().any(|c| c.face == f);
        let (mut faces, mut axis) = (joined(first, &next, |_, f| free(f)), None);
        if faces.len() > 1 {
            axis = axis_of(&faces);
            if axis.is_none() {
                // More than one cone: only the faces that lie on the cone of the first one.
                faces = joined(first, &next, |have, f| {
                    free(f) && axis_of(&[have, &[f]].concat()).is_some()
                });
                axis = axis_of(&faces).filter(|_| faces.len() > 1);
            }
        }
        let (mut group, rest): (Vec<Chamfer>, Vec<Chamfer>) =
            left.into_iter().partition(|c| faces.contains(&c.face));
        left = rest;
        let band = axis.and_then(|a| size(brep, &faces, a));
        if band.is_some_and(|(width, _)| width <= MAX_CHAMFER_WIDTH) {
            group.iter_mut().for_each(|c| c.axis = axis);
            out.push(group);
        } else {
            // No one band that a chamfer tool can cut, so no one finding can stand for them.
            out.extend(group.into_iter().map(|c| vec![c]));
        }
    }
    out
}

/// The face `first` and those that are joined to it over `next`, each one that `fits` the faces
/// found before it.
fn joined(
    first: usize,
    next: &HashMap<usize, Vec<usize>>,
    fits: impl Fn(&[usize], usize) -> bool,
) -> Vec<usize> {
    let (mut all, mut seen, mut k) = (vec![first], vec![first], 0);
    while let Some(f) = all.get(k).copied() {
        for &n in next.get(&f).into_iter().flatten() {
            if !seen.contains(&n) {
                seen.push(n);
                if fits(&all, n) {
                    all.push(n);
                }
            }
        }
        k += 1;
    }
    all
}

/// True when `faces` lie on one cone about `axis`, so one axis line, one tip and one angle. Each
/// corner of the mesh lies on that cone; so do the ends and the middle of each edge, which are on the
/// true surface, and the exact normals there are those of the cone.
fn one_cone(brep: &Brep, faces: &[usize], axis: V) -> bool {
    let all: Option<Vec<&Face>> = faces.iter().map(|&f| brep.faces.get(f)).collect();
    let Some(cone) = all.and_then(|all| Cone::fit(&all, axis)) else {
        return false;
    };
    let on = |p: V| {
        let [x, y, h] = cone.local(p);
        (x.hypot(y) - cone.radius(h)).abs() < ON
    };
    let square = |p: V, n: V| {
        let [x, y, _] = cone.local(p);
        let r = x.hypot(y);
        // At the tip there is no normal.
        let [a, b, c] = cone.frame.map(|d| dot(unit(n), d));
        let cos = (a * x / r + b * y / r - c * cone.slope) / cone.slope.hypot(1.0);
        r < ON || cos.abs() > ANGLE_TOL.to_radians().cos()
    };
    let mut sides = brep.edges.iter().flat_map(|e| {
        let mine = e.faces.iter().enumerate();
        mine.filter(|(_, f)| faces.contains(f))
            .map(move |(i, _)| (e, i))
    });
    sides.all(|(e, i)| {
        let normal = e.normals.as_ref().and_then(|n| n.get(i));
        [e.a, e.b, e.mid].into_iter().all(on) && normal.is_none_or(|n| square(e.mid, *n))
    })
}

/// The corners of a face's triangles.
fn corners(f: &Face) -> impl Iterator<Item = [V; 3]> + '_ {
    f.triangles.iter().filter_map(|t| {
        let at = |k: usize| f.vertices.get(t[k]).copied();
        Some([at(0)?, at(1)?, at(2)?])
    })
}

/// The slant width and the length along the edge, in mm, of what `faces` cover together of one cone
/// about `axis`: the slant from the smallest to the largest radius, and the mean over that slant of
/// the arc that is covered at one height. None when they do not lie on one cone, or when a height
/// between their ends has none of them, so that they are not one band.
pub(crate) fn size(brep: &Brep, faces: &[usize], axis: V) -> Option<(f64, f64)> {
    let faces: Option<Vec<&Face>> = faces.iter().map(|&f| brep.faces.get(f)).collect();
    let faces = faces?;
    let cone = Cone::fit(&faces, axis)?;
    let (low, high) = (cone.low, cone.high);
    let triangles: Vec<[V; 3]> = faces
        .iter()
        .flat_map(|f| corners(f))
        .map(|t| t.map(|p| cone.local(p)))
        .collect();
    let mut sum = 0.0;
    for i in 0..HEIGHTS {
        let h = low + (high - low) * (i as f64 + 0.5) / HEIGHTS as f64;
        let turn: f64 = triangles.iter().filter_map(|t| turn_at(t, h)).sum();
        // More than once round is no cone without a fold.
        if !(NO_TURN..TAU + 1e-3).contains(&turn) {
            return None;
        }
        sum += turn * cone.radius(h);
    }
    let width = (high - low) * cone.slope.hypot(1.0);
    Some((width, sum / HEIGHTS as f64))
}

/// The turn about the axis, in radians, of the line in which the height `h` cuts a triangle.
fn turn_at(t: &[V; 3], h: f64) -> Option<f64> {
    let cut = |a: V, b: V| {
        let part = (h - a[2]) / (b[2] - a[2]);
        ((a[2] < h) != (b[2] < h)).then(|| {
            let at = |k: usize| a[k] + part * (b[k] - a[k]);
            at(1).atan2(at(0))
        })
    };
    let [a, b, c] = *t;
    let mut ends = [cut(a, b), cut(b, c), cut(c, a)].into_iter().flatten();
    let (x, y) = (ends.next()?, ends.next()?);
    Some(((x - y + PI).rem_euclid(TAU) - PI).abs())
}

/// The cone on which faces lie.
struct Cone {
    /// Two directions square to the axis, and the axis.
    frame: [V; 3],
    /// Where the axis is along the first two.
    middle: [f64; 2],
    /// The radius at the height h is `start + slope * h`.
    start: f64,
    slope: f64,
    low: f64,
    high: f64,
}

impl Cone {
    fn fit(faces: &[&Face], axis: V) -> Option<Cone> {
        let (u, v) = square_to(axis);
        let frame = [u, v, axis];
        let points: Vec<V> = faces
            .iter()
            .flat_map(|f| &f.vertices)
            .map(|p| frame.map(|d| dot(*p, d)))
            .collect();
        let heights = points.iter().map(|p| p[2]);
        let (low, high) = (
            heights.clone().fold(f64::MAX, f64::min),
            heights.fold(f64::MIN, f64::max),
        );
        if high - low <= 1e-6 {
            return None;
        }
        // Corners on a chord lie inside the cone and none lies outside it: leave out the innermost
        // ones until the others lie on one cone.
        let mut kept = points.clone();
        for _ in 0..ROUNDS {
            let (middle, start, slope) = through(&kept)?;
            let cone = Cone {
                frame,
                middle,
                start,
                slope,
                low,
                high,
            };
            let off = |p: &V| radius(p, middle) - cone.radius(p[2]);
            let least = kept.iter().map(off).fold(f64::MAX, f64::min);
            let most = kept.iter().map(off).fold(f64::MIN, f64::max);
            if most - least < ON / 10.0 {
                let ends = [low, high].map(|h| cone.radius(h));
                let inside = -CHORD * ends[0].max(ends[1]) - ON;
                let all = points.iter().all(|p| (inside..ON).contains(&off(p)));
                // Both ends lie on the same side of the tip.
                return (all && ends[0].min(ends[1]) > -ON).then_some(cone);
            }
            kept.retain(|p| off(p) >= least + 0.3 * (most - least));
        }
        None
    }

    fn radius(&self, h: f64) -> f64 {
        self.start + self.slope * h
    }

    /// A point from the axis: along the two directions square to it, and its height.
    fn local(&self, p: V) -> V {
        let [x, y, h] = self.frame.map(|d| dot(p, d));
        [x - self.middle[0], y - self.middle[1], h]
    }
}

/// The middle of the cone nearest to `points`, its radius at the height 0 and its slope: the middle
/// of the circles for a slope, then the slope for that middle. With corners at two heights the first
/// middle is that; with more it settles in a few rounds.
fn through(points: &[V]) -> Option<([f64; 2], f64, f64)> {
    let (mut middle, mut start, mut slope) = ([0.0; 2], 0.0, 0.0);
    for _ in 0..8 {
        middle = middle_of(points, slope)?;
        (start, slope) = line(points.iter().map(|p| (p[2], radius(p, middle))))?;
    }
    Some((middle, start, slope))
}

/// How far `p` lies from the axis through `middle`.
fn radius(p: &V, middle: [f64; 2]) -> f64 {
    (p[0] - middle[0]).hypot(p[1] - middle[1])
}

/// The line `start + slope * x` nearest to the points (x, y).
fn line(points: impl Iterator<Item = (f64, f64)> + Clone) -> Option<(f64, f64)> {
    let n = points.clone().count() as f64;
    let (sx, sy) = points
        .clone()
        .fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1));
    let (mx, my) = (sx / n, sy / n);
    let (sxx, sxy) = points.fold((0.0, 0.0), |s, (x, y)| {
        (s.0 + (x - mx) * (x - mx), s.1 + (x - mx) * (y - my))
    });
    let slope = sxy / sxx;
    slope.is_finite().then_some((my - slope * mx, slope))
}

/// The point that the axis of a cone of the slope `slope` goes through: with (a, b) for it, each
/// point has (x - a)^2 + (y - b)^2 = (slope (h - tip))^2, which is linear in a, b and two more
/// numbers once slope^2 h^2 is known.
fn middle_of(points: &[V], slope: f64) -> Option<[f64; 2]> {
    let n = points.len() as f64;
    let mean = points.iter().fold([0.0; 3], |s, p| {
        [s[0] + p[0] / n, s[1] + p[1] / n, s[2] + p[2] / n]
    });
    let mut m = [[0.0; 5]; 4];
    for p in points {
        let [x, y, h] = sub(*p, mean);
        let row = [x, y, h, 1.0, x * x + y * y - slope * slope * h * h];
        for (i, line) in m.iter_mut().enumerate() {
            for (k, cell) in line.iter_mut().enumerate() {
                *cell += row[i] * row[k];
            }
        }
    }
    let [a, b, ..] = solve(m)?;
    Some([mean[0] + a / 2.0, mean[1] + b / 2.0])
}

/// The solution of four linear equations, by elimination with the largest pivot; None when they do
/// not give one.
fn solve(mut m: [[f64; 5]; 4]) -> Option<[f64; 4]> {
    let most = m.iter().flatten().fold(0.0_f64, |s, x| s.max(x.abs()));
    for k in 0..4 {
        let pivot = (k..4).max_by(|&i, &j| m[i][k].abs().total_cmp(&m[j][k].abs()))?;
        m.swap(k, pivot);
        let top = m[k];
        if top[k].abs() <= 1e-12 * most {
            return None;
        }
        for (i, row) in m.iter_mut().enumerate() {
            if i != k {
                let share = row[k] / top[k];
                for (cell, above) in row.iter_mut().zip(top) {
                    *cell -= share * above;
                }
            }
        }
    }
    Some([0, 1, 2, 3].map(|k| m[k][4] / m[k][k]))
}

#[cfg(test)]
#[path = "cone_parts_tests.rs"]
mod tests;
