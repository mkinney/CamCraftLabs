//! Steps in the wall that repeat on copies of a face about the pull axis (CamCraftLabs#967). A step
//! that the samples found on one copy is turned onto every other copy and the wall is measured
//! there, so the row depends little on where the samples fall on each copy, or on its size.
//! Provenance: our own geometry; the ray test is machinability's.

use crate::axis::Axis;
use crate::refine::{Grid, Step};
use crate::repeat::same_kinds;
use crate::repeat::{
    Copies, closes, copy, related, same_change, same_faces, steps_of_one, stood, turned_from, widen,
};
use crate::sample::{Field, dist};
use crate::topo::cluster_later;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, scale};
use std::collections::{BTreeMap, BTreeSet};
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

/// A step that is there on every copy.
pub(crate) struct Repeat {
    /// The number of copies, evenly spaced around the axis.
    pub count: usize,
    /// The steps found on any of the copies.
    pub steps: Vec<usize>,
    /// The faces of the steps, with all their copies.
    pub faces: Vec<usize>,
}

/// The middle of the surface of each face, and its area, from the mesh.
fn middles(brep: &Brep, mesh: &Mesh) -> Vec<(V, f64)> {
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
fn copies(brep: &Brep, mesh: &Mesh, axis: &Axis) -> Copies {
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
fn wall_at(mesh: &Mesh, p: V, n: V, face: usize) -> Option<f64> {
    let inward = scale(n, -1.0);
    let (near, k) = mesh.hit(add(p, scale(n, COPY_MM)), inward)?;
    if near > 2.0 * COPY_MM || mesh.tris.get(k)?.face != face {
        return None;
    }
    let start = near - COPY_MM + 1e-3;
    let (wall, _) = mesh.hit(add(p, scale(inward, start)), inward)?;
    Some(wall + 1e-3)
}

fn divisor(a: usize, b: usize) -> usize {
    if b == 0 { a } else { divisor(b, a % b) }
}

/// The numbers of copies that a step between two faces can have, the largest first: the turns that
/// suit both of them. A face alone, such as a floor that all the copies stand on, suits any turn.
fn counts(copies: &Copies, faces: [usize; 2]) -> Vec<usize> {
    let of = |f: usize| copies.get(f)?.as_ref().map(Vec::len);
    let mut all = match (of(faces[0]), of(faces[1])) {
        (Some(a), Some(b)) => vec![divisor(a, b)],
        (Some(a), None) | (None, Some(a)) => vec![a],
        (None, None) => {
            let of_part: BTreeSet<usize> = copies.iter().flatten().map(Vec::len).collect();
            let of_part = of_part.into_iter().rev();
            std::iter::once(ROUND).chain(of_part).collect()
        }
    };
    all.retain(|&n| n >= 3);
    all
}

/// True when the step is there on every copy: both ends stand there, on the same walls.
fn on_every_copy(
    (mesh, axis, field, copies): (&Mesh, &Axis, &Field, &Copies),
    step: &Step,
    n: usize,
) -> bool {
    let tol = WALL_TOL_MM + CHANGE_PART * step.2;
    let ends = [step.0, step.1].map(|i| (&field.samples[i], field.wall(i)));
    (1..n).all(|k| {
        let angle = TAU * k as f64 / n as f64;
        ends.iter().all(|(sm, wall)| {
            let there = wall_at(
                mesh,
                axis.turned(sm.p, angle),
                axis.along(sm.n, angle),
                copy(copies, sm.face, k, n),
            );
            matches!((there, wall), (Some(t), Some(w)) if (t - w).abs() <= tol)
        })
    })
}

/// The part turned by even turns: all the sectors are looked at as one.
struct Sectors<'a> {
    axis: &'a Axis,
    turn: f64,
}

impl Sectors<'_> {
    /// The point `p` turned into the first sector.
    fn fold(&self, p: V) -> V {
        let sector = (self.axis.polar(p).2 / self.turn).floor();
        self.axis.turned(p, -self.turn * sector)
    }

    /// A folded point, and where it stands seen from the sectors beside the first one.
    fn seen(&self, p: V) -> [V; 3] {
        [0.0, -self.turn, self.turn].map(|a| self.axis.turned(p, a))
    }

    /// The distance between two folded points.
    fn dist(&self, p: V, q: V) -> f64 {
        let all = self.seen(p).map(|p| dist(p, q));
        all.into_iter().fold(f64::MAX, f64::min)
    }
}

/// The steps that are on every copy, for one number of copies.
#[derive(Default)]
struct Found {
    steps: Vec<usize>,
    /// The folded middle of each step.
    places: Vec<V>,
    /// The places of the steps that were measured on every copy.
    measured: Vec<V>,
}

/// The steps that repeat on every copy of their faces, one entry for each place of the pattern,
/// and the other steps. Steps are one place when they are within `reach` mm of each other (or are
/// joined by such steps) after a turn onto the same copy and are the same step: faces of one
/// feature, or one change on faces of one kind; a failed step near such a place, no larger, joins
/// it too, as the mesh of a curved face is not the same on each copy.
pub(crate) fn repeats(
    (brep, mesh, axis): (&Brep, &Mesh, &Axis),
    field: &Field,
    steps: &[Step],
    reach: f64,
) -> (Vec<Repeat>, Vec<usize>) {
    let copies = copies(brep, mesh, axis);
    let part = (mesh, axis, field, &copies);
    let faces = |s: usize| [steps[s].0, steps[s].1].map(|i| field.samples[i].face);
    let middle = |s: usize| {
        let [a, b] = [steps[s].0, steps[s].1].map(|i| field.samples[i].p);
        scale(add(a, b), 0.5)
    };
    let sectors = |n: usize| {
        let turn = TAU / n as f64;
        Sectors { axis, turn }
    };
    // The largest change first. A smaller one well within reach of a measured step is at its place
    // (speed only: it would belong there with any answer).
    let mut order: Vec<usize> = (0..steps.len()).collect();
    order.sort_by(|&a, &b| steps[b].2.total_cmp(&steps[a].2).then(a.cmp(&b)));
    let mut by_count: BTreeMap<usize, Found> = BTreeMap::new();
    let mut failed = Vec::new();
    for s in order {
        let on = counts(&copies, faces(s)).into_iter().find_map(|n| {
            let sectors = sectors(n);
            let place = sectors.fold(middle(s));
            let found = by_count.entry(n).or_default();
            let near = |q: &V| sectors.dist(place, *q) <= reach / 2.0;
            if !found.measured.iter().any(near) {
                if !on_every_copy(part, &steps[s], n) {
                    return None;
                }
                found.measured.push(place);
            }
            found.steps.push(s);
            found.places.push(place);
            Some(())
        });
        if on.is_none() {
            failed.push(s);
        }
    }
    let mut out = Vec::new();
    for (n, all) in by_count.into_iter().rev() {
        let (sectors, places) = (sectors(n), all.places);
        let grid = Grid::new(places.iter().copied().enumerate(), reach);
        // Each place within reach of `p`, with its distance.
        let near = |p: V| {
            let mut near: Vec<(usize, f64)> = Vec::new();
            for q in sectors.seen(p) {
                let around = grid.around(q, reach).into_iter();
                near.extend(
                    around
                        .map(|k| (k, dist(q, places[k])))
                        .filter(|x| x.1 <= reach),
                );
            }
            near.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
            near.dedup_by_key(|x| x.0);
            near
        };
        // Steps of one feature, or the same step on faces of one kind (CamCraftLabs#1059): two
        // features within reach stay apart, the two samples of one transition join (the arms of
        // CamCraftLabs#977). The closes answer the feature at a glance, not by trying the turns.
        let close = closes(&copies, n);
        let turns = turned_from(&close);
        let step_faces: Vec<[usize; 2]> = all.steps.iter().map(|&s| faces(s)).collect();
        let face_places = crate::faceids::places(brep);
        let alike = |i: usize, x: usize| {
            steps_of_one(&close, step_faces[i], step_faces[x])
                || (same_change(steps[all.steps[i]].2, steps[all.steps[x]].2)
                    && same_kinds(brep, &face_places, step_faces[i], step_faces[x]))
        };
        let groups = cluster_later(places.len(), |i| {
            let later = near(places[i])
                .into_iter()
                .filter(|x| x.0 > i && alike(i, x.0));
            later.map(|x| x.0).collect()
        });
        let mut group_of = vec![0; places.len()];
        for (g, group) in groups.iter().enumerate() {
            group.iter().for_each(|&k| group_of[k] = g);
        }
        let found = groups.iter();
        let found = found.map(|g| g.iter().map(|&k| all.steps[k]).collect());
        let mut found: Vec<Vec<usize>> = found.collect();
        let largest = |g: &Vec<usize>| g.iter().map(|&s| steps[s].2).fold(0.0, f64::max);
        let most: Vec<f64> = found.iter().map(largest).collect();
        // The faces of one feature as any step of a group stands on (CamCraftLabs#1059): a face
        // of a failed step joins the group when it is among them, and a step that joins keeps
        // its faces among them, as the tries over the members of the group did.
        let mut rel: Vec<BTreeSet<usize>> = found
            .iter()
            .map(|g| {
                let faces_of: Vec<[usize; 2]> = g.iter().map(|&t| faces(t)).collect();
                related(&close, &turns, &faces_of)
            })
            .collect();
        for s in std::mem::take(&mut failed) {
            let place = sectors.fold(middle(s));
            let sf = faces(s);
            let fits = |k: usize| {
                let most = most[group_of[k]];
                (steps[s].2 <= most || same_change(steps[s].2, most))
                    && sf.iter().any(|&f| rel[group_of[k]].contains(&f))
            };
            let near = near(place).into_iter().filter(|x| fits(x.0));
            match near.min_by(|a, b| a.1.total_cmp(&b.1)) {
                Some((k, _)) => {
                    let g = group_of[k];
                    found[g].push(s);
                    for &f in sf.iter() {
                        widen(&mut rel[g], &close, &turns, f);
                    }
                }
                None => failed.push(s),
            }
        }
        for steps in found {
            let all = stood(&steps, faces)
                .into_iter()
                .flat_map(|f| (0..n).map(move |k| (f, k)));
            let faces: BTreeSet<usize> = all.map(|(f, k)| copy(&copies, f, k, n)).collect();
            out.push(Repeat {
                count: n,
                steps,
                faces: faces.into_iter().collect(),
            });
        }
    }
    // The order of the steps comes from the triangles, which say nothing about the shape.
    let largest = |r: &Repeat| r.steps.iter().map(|&s| steps[s].2).fold(0.0, f64::max);
    out.sort_by(|a, b| {
        let by_count = b.count.cmp(&a.count).then_with(|| a.faces.cmp(&b.faces));
        by_count.then(largest(b).total_cmp(&largest(a)))
    });
    failed.sort_unstable();
    (out, failed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample::Field;
    use machinability::reader::load;

    /// The 16 flutes of the cup of CamCraftLabs#966 stand 22.5 degrees apart.
    #[test]
    fn a_step_repeats_on_the_flutes_and_a_changed_flute_ends_that() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/mold/solidcraft/");
        let brep = load(&format!("{root}fluted_cup.brep.json")).unwrap();
        let mesh = Mesh::from_brep(&brep);
        let axis = Axis::of(&mesh, [0.0, 0.0, 1.0]);
        let copies = copies(&brep, &mesh, &axis);
        let mut flutes = copies[68].clone().unwrap();
        flutes.sort_unstable();
        assert_eq!(flutes, (38..=68).step_by(2).collect::<Vec<_>>());
        let field = Field::compute(&mesh, 3.0);
        let walls = field.of_face(68).into_iter();
        let mut walls: Vec<(usize, f64)> =
            walls.filter_map(|i| Some((i, field.wall(i)?))).collect();
        walls.sort_by(|a, b| a.1.total_cmp(&b.1));
        let (thin, thick) = (walls[0], walls[walls.len() - 1]);
        let step = (thin.0, thick.0, thick.1 - thin.1, 3.0);
        assert!(step.2 > 1.0);
        assert!(on_every_copy((&mesh, &axis, &field, &copies), &step, 16));
        let (found, rest) = repeats((&brep, &mesh, &axis), &field, &[step], 5.0);
        assert_eq!((found.len(), rest.len()), (1, 0));
        assert_eq!((found[0].count, &found[0].faces), (16, &flutes));
        // One flute 1 mm deeper: the step is not the same on all of them.
        let mut other = Mesh::from_brep(&brep);
        let (at, _) = middles(&brep, &mesh)[40];
        let out = axis.polar(at).2;
        for t in other.tris.iter_mut().filter(|t| t.face == 40) {
            let by = axis.along([1.0, 0.0, 0.0], out - axis.polar([1e6, 0.0, 0.0]).2);
            for p in [&mut t.a, &mut t.b, &mut t.c] {
                *p = add(*p, scale(by, -0.9));
            }
        }
        assert!(!on_every_copy((&other, &axis, &field, &copies), &step, 16));
    }

    /// The steps of one group stand on the faces of one feature (CamCraftLabs#1059): the flutes of
    /// the cup are copies of each other, and no flute face is a copy of the cone or the torus.
    #[test]
    fn the_steps_of_two_features_are_not_one_feature() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/mold/solidcraft/");
        let brep = load(&format!("{root}fluted_cup.brep.json")).unwrap();
        let mesh = Mesh::from_brep(&brep);
        let axis = Axis::of(&mesh, [0.0, 0.0, 1.0]);
        let copies = copies(&brep, &mesh, &axis);
        let close = closes(&copies, 16);
        assert!(steps_of_one(&close, [38, 38], [54, 54]));
        assert!(steps_of_one(&close, [38, 40], [42, 44]));
        assert!(steps_of_one(&close, [2, 3], [2, 2]));
        assert!(steps_of_one(&close, [2, 3], [3, 3]));
        assert!(!steps_of_one(&close, [38, 38], [2, 2]));
        assert!(!steps_of_one(&close, [38, 40], [3, 3]));
        assert!(!steps_of_one(&close, [38, 38], [101, 101]));
    }
}
