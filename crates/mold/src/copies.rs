//! The copies of a face about the pull axis, and the numbers of turns a wall step between two
//! faces can have (CamCraftLabs#967). Provenance: our own geometry; the ray test is
//! machinability's.

use crate::axis::Axis;
use crate::refine::{Step, tolerance};
use crate::repeat::{Copies, copy, same_change, same_faces};
use crate::sample::{Field, dist};
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, dot, scale};
use std::collections::BTreeSet;
use std::f64::consts::TAU;

/// The middles of the copies of a face are the turned middle of the first one within this many mm
/// (our own choice, for the tolerance of the mesh of a curved face).
const COPY_MM: f64 = 0.5;
/// The wall at a turned point is the same when it differs by at most this (mm, for the flat
/// triangles of a curved face) plus CHANGE_PART of the change of the step (our own choice).
const WALL_TOL_MM: f64 = 0.1;
/// With both ends off by this share the change itself is off by a quarter, as for other places.
const CHANGE_PART: f64 = 0.125;
/// A step between faces that go round the axis is looked for at this many even turns (our own
/// choice), and then at the numbers of copies that the other faces of the part have.
const ROUND: usize = 36;
/// Two changes within this many mm are equal: the rounding of a turned copy must not tell them apart.
const SAME_MM: f64 = 1e-6;
/// The normals of one flat face differ by no more than this in their dot product (rounding only).
const FLAT: f64 = 1e-9;

/// The middle of the surface of each face, and its area, from the mesh.
pub(crate) fn middles(brep: &Brep, mesh: &Mesh) -> Vec<(V, f64)> {
    let mut sums = vec![([0.0; 3], 0.0); brep.faces.len()];
    for t in &mesh.tris {
        if let Some((sum, area)) = sums.get_mut(t.face) {
            *sum = add(*sum, scale(add(t.a, add(t.b, t.c)), t.area / 3.0));
            *area += t.area;
        }
    }
    let middle = |(sum, area): (V, f64)| (scale(sum, 1.0 / f64::max(area, 1e-12)), area);
    sums.into_iter().map(middle).collect()
}

/// The copies of every face: the largest number of even turns, three or more, that each put the
/// face on a face of the same kind and size.
pub(crate) fn copies(brep: &Brep, mesh: &Mesh, axis: &Axis) -> Copies {
    let middles = middles(brep, mesh);
    let polars: Vec<_> = middles.iter().map(|m| axis.polar(m.0)).collect();
    let face_places = crate::faceids::places(brep);
    let shape = |id: usize| -> Vec<(&str, f64)> {
        crate::faceids::face(brep, &face_places, id)
            .map(|f| vec![(f.kind.as_str(), f.area)])
            .unwrap_or_default()
    };
    let mut out: Copies = vec![None; middles.len()];
    for i in 0..middles.len() {
        // A face round the axis is not repeated about it.
        if out[i].is_some() || middles[i].1 <= 0.0 || polars[i].0 <= 2.0 * COPY_MM {
            continue;
        }
        let (r, h, _) = polars[i];
        let like: Vec<usize> = (0..middles.len())
            .filter(|&k| (polars[k].0 - r).abs() <= COPY_MM && (polars[k].1 - h).abs() <= COPY_MM)
            .filter(|&k| middles[k].1 > 0.0 && same_faces(shape(i), shape(k)))
            .collect();
        let ring = (3..=like.len()).rev().find_map(|n| {
            let mut ring = vec![i];
            for k in 1..n {
                let to = axis.turned(middles[i].0, TAU * k as f64 / n as f64);
                let off = |f: usize| dist(middles[f].0, to);
                let near = like.iter().copied();
                let near = near.min_by(|&f, &g| off(f).total_cmp(&off(g)))?;
                if off(near) > COPY_MM || ring.contains(&near) {
                    return None;
                }
                ring.push(near);
            }
            Some(ring)
        });
        // The turns from every other face of the ring go through the same faces.
        for k in 0..ring.as_ref().map_or(0, Vec::len) {
            let mut from = ring.clone().unwrap_or_default();
            from.rotate_left(k);
            let face = from[0];
            out[face] = Some(from);
        }
    }
    out
}

/// The length of the ray into the part from `p`, against the outward direction `n`, where the
/// surface within COPY_MM of `p` is `face`. `Field::wall` asks more of a wall, but the step that is
/// compared passed that, and at its limits the flat triangles of a copy decide by chance.
pub(crate) fn wall_at(mesh: &Mesh, p: V, n: V, face: usize) -> Option<f64> {
    let inward = scale(n, -1.0);
    let (near, k) = mesh.hit(add(p, scale(n, COPY_MM)), inward)?;
    if near > 2.0 * COPY_MM || mesh.tris.get(k)?.face != face {
        return None;
    }
    let start = near - COPY_MM + 1e-3;
    let (wall, _) = mesh.hit(add(p, scale(inward, start)), inward)?;
    Some(wall + 1e-3)
}

pub(crate) fn divisor(a: usize, b: usize) -> usize {
    if b == 0 { a } else { divisor(b, a % b) }
}

/// The numbers of copies that a step between two faces can have, the largest first: the turns that
/// suit both of them. A face alone, such as a floor that all the copies stand on, suits any turn.
/// The smaller patterns are tried too (CamCraftLabs#1062): every divisor of the numbers of the
/// copies, three or more, so arms of two thicknesses in turn give a row for each thickness.
pub(crate) fn counts(copies: &Copies, faces: [usize; 2]) -> Vec<usize> {
    let of = |f: usize| copies.get(f)?.as_ref().map(Vec::len);
    // The divisors of `n` from three up, the largest first.
    let divisors = |n: usize| -> Vec<usize> {
        let mut out: Vec<usize> = (3..=n).filter(|&d| n.is_multiple_of(d)).collect();
        out.reverse();
        out
    };
    let mut all = match (of(faces[0]), of(faces[1])) {
        (Some(a), Some(b)) => divisors(divisor(a, b)),
        (Some(a), None) | (None, Some(a)) => divisors(a),
        (None, None) => {
            let of_part: BTreeSet<usize> = copies.iter().flatten().map(Vec::len).collect();
            let of_part = of_part.into_iter().rev();
            std::iter::once(ROUND).chain(of_part).collect()
        }
    };
    all.retain(|&n| n >= 3);
    all
}

/// How a step stands at the `k`-th of the `n` even turns.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Place {
    /// Both ends stand on the same walls as at the first turn, and the change is over the
    /// tolerance: the change measured there.
    Step(f64),
    /// Both ends stand on the same walls, but the change measured there is not over the tolerance.
    Under,
    /// An end does not stand on the same wall: the copies differ, as arms of two thicknesses do.
    Differs,
}

/// The step at the `k`-th of the `n` even turns: both ends on the same walls as at the first
/// turn, and the change measured there over the tolerance (CamCraftLabs#1061: a place counts only
/// when a step over the tolerance is measured there).
fn place(
    (mesh, axis, field, copies): (&Mesh, &Axis, &Field, &Copies),
    step: &Step,
    k: usize,
    n: usize,
) -> Place {
    let tol = WALL_TOL_MM + CHANGE_PART * step.2;
    let angle = TAU * k as f64 / n as f64;
    let walls = [field.wall(step.0), field.wall(step.1)];
    let there = [step.0, step.1].map(|i| {
        let sm = &field.samples[i];
        wall_at(
            mesh,
            axis.turned(sm.p, angle),
            axis.along(sm.n, angle),
            copy(copies, sm.face, k, n),
        )
    });
    // Both ends stand on the same walls as at the first turn ...
    let same = there
        .iter()
        .zip(&walls)
        .all(|(t, w)| matches!((t, w), (Some(t), Some(w)) if (t - w).abs() <= tol));
    if !same {
        return Place::Differs;
    }
    // ... and the step measured at this place is over the tolerance.
    match (there[0], there[1]) {
        (Some(a), Some(b)) if (a - b).abs() > tolerance(a.min(b)) => Place::Step((a - b).abs()),
        _ => Place::Under,
    }
}

/// How the step stands on all the copies of `n` turns: `Differs` when the copies differ at any
/// turn, else `Under` when the step is under the tolerance at any, else a step at every one
/// (`None`). A smaller pattern is tried at once when the copies differ (CamCraftLabs#1062). A step on
/// the same walls that is under the tolerance at a copy can be a poor sample of a step of the `n`
/// turns (CamCraftLabs#1061), so `ring::repeats` tries a smaller pattern for it only when no step of
/// the `n` turns is near (CamCraftLabs#1098). Every turn is looked at, so the answer does not hang
/// on which of them comes first.
pub(crate) fn fit(part: (&Mesh, &Axis, &Field, &Copies), step: &Step, n: usize) -> Option<Place> {
    let mut out = None;
    for k in 1..n {
        match place(part, step, k, n) {
            Place::Differs => return Some(Place::Differs),
            Place::Under => out = Some(Place::Under),
            Place::Step(_) => {}
        }
    }
    out
}

/// True when the step is there on every copy: at every turned place both ends stand on the same
/// walls, and a step over the tolerance is measured there.
#[cfg(test)]
pub(crate) fn on_every_copy(part: (&Mesh, &Axis, &Field, &Copies), step: &Step, n: usize) -> bool {
    fit(part, step, n).is_none()
}

/// The turns, of the `n` even ones, where the step is over the tolerance, each with the wall change
/// measured there (CamCraftLabs#1061): the places a row of the step may claim. The first place is
/// where the step was found, so it keeps the change it was found with: the ray of `wall_at` starts
/// outside the part and can meet a near body there that the first measure passed.
fn step_changes(part: (&Mesh, &Axis, &Field, &Copies), step: &Step, n: usize) -> Vec<(usize, f64)> {
    let change = |k: usize| match place(part, step, k, n) {
        Place::Step(c) => Some((k, c)),
        _ => None,
    };
    std::iter::once((0, step.2))
        .chain((1..n).filter_map(change))
        .collect()
}

/// The change of a step for the choice of the sample that a row shows (CamCraftLabs#1098): the
/// measured one, but less for two samples of one flat ramp over a flat face. Their rays run along
/// the ramp's normal, so both are longer than the wall there: on a 45 degree ramp they show 1.4 times
/// the change between them, which can be over the height of the step. The change of the distance from
/// the flat face is the ray's times the cosine of the slope.
pub(crate) fn square_change(field: &Field, step: &Step) -> f64 {
    let (i, j) = (step.0, step.1);
    let one = |a: V, b: V| dot(a, b) >= 1.0 - FLAT;
    let flat = one(field.samples[i].n, field.samples[j].n) && one(field.back[i], field.back[j]);
    let slope = field.facing[i].abs();
    if flat && slope < 1.0 - FLAT {
        step.2 * slope
    } else {
        step.2
    }
}

/// The largest change of the step of a row at its place `k`: the one measured there with `step`, or a
/// larger one, up to `most`, that the samples found within `reach` mm on the same copy
/// (CamCraftLabs#1098). `step` turned onto another copy can stand halfway up a ramp that starts later
/// there; the samples of that copy reach its full height, as those that gave the row its largest
/// change did, though they can be in another row. A face round the axis is on every copy, so it does
/// not tell which one a sample stands on.
fn largest_at(
    (axis, field, copies): (&Axis, &Field, &Copies),
    (step, k, change): (&Step, usize, f64),
    n: usize,
    steps: &[Step],
    (most, reach): (f64, f64),
) -> f64 {
    let faces = |s: &Step| [s.0, s.1].map(|i| field.samples[i].face);
    let middle = |s: &Step| scale(add(field.samples[s.0].p, field.samples[s.1].p), 0.5);
    let repeats = |f: &usize| copies.get(*f).is_some_and(Option::is_some);
    let there = faces(step).into_iter().filter(repeats);
    let there: Vec<usize> = there.map(|f| copy(copies, f, k, n)).collect();
    let at = axis.turned(middle(step), TAU * k as f64 / n as f64);
    let on_it = steps
        .iter()
        .filter(|s| s.2 > change && s.2 <= most + SAME_MM);
    let on_it = on_it.filter(|s| faces(s).iter().any(|f| there.contains(f)));
    let near = on_it.filter(|s| dist(middle(s), at) <= reach);
    near.map(|s| s.2.min(most)).fold(change, f64::max)
}

/// The number of places a row of the steps `row` claims, and the least and the greatest change at
/// them (CamCraftLabs#1061). A row holds many samples of one step, and some of them miss it on a
/// copy: a ramp that starts 0.1 mm further out puts one end on another face there. So the row
/// claims the places of the step that is measured at the most of them, among the steps that are
/// like the largest change (`square_change`); of equal ones, the largest. The order of the steps does not
/// count. The change at each place is the largest one there (`largest_at`). The largest change of
/// the row is in the range too: the row shows it.
pub(crate) fn row_places(
    part: (&Mesh, &Axis, &Field, &Copies),
    steps: &[Step],
    row: &[usize],
    n: usize,
    reach: f64,
) -> (usize, (f64, f64)) {
    let mut like: Vec<&Step> = row.iter().filter_map(|&s| steps.get(s)).collect();
    let square = |s: &Step| square_change(part.2, s);
    like.sort_by(|a, b| square(b).total_cmp(&square(a)));
    let largest = like.first().map_or(0.0, |s| s.2);
    let mut most: Option<(&Step, Vec<(usize, f64)>)> = None;
    for step in like.into_iter().filter(|s| same_change(s.2, largest)) {
        let changes = step_changes(part, step, n);
        let all = changes.len() == n;
        if most.as_ref().is_none_or(|m| changes.len() > m.1.len()) {
            most = Some((step, changes));
        }
        if all {
            break;
        }
    }
    let Some((step, changes)) = most else {
        return (0, (largest, largest));
    };
    let of = (part.1, part.2, part.3);
    let at = |&(k, c): &(usize, f64)| largest_at(of, (step, k, c), n, steps, (largest, reach));
    let range = changes.iter().map(at).fold((largest, largest), |r, c| {
        (f64::min(r.0, c), f64::max(r.1, c))
    });
    (changes.len(), range)
}

#[cfg(test)]
#[path = "copies_tests.rs"]
mod tests;
