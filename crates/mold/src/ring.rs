//! Steps in the wall that repeat on copies of a face about the pull axis (CamCraftLabs#967). A step
//! that the samples found on one copy is turned onto every other copy and the wall is measured
//! there, so the row depends little on where the samples fall on each copy, or on its size.
//! Provenance: our own geometry; the ray test is machinability's.

use crate::axis::Axis;
use crate::copies::{Place, copies, counts, fit, row_places, shown};
use crate::refine::{Grid, Step};
use crate::repeat::same_kinds;
use crate::repeat::{
    closes, copy, one_ring, related, same_change, steps_of_one, stood, turned_from, widen,
};
use crate::sample::{Field, dist};
use crate::topo::cluster_later;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, scale};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;

/// A step that repeats on the copies of one feature about the pull axis (CamCraftLabs#967).
pub(crate) struct Repeat {
    /// The places that have the row's step over the tolerance, each measured there
    /// (CamCraftLabs#1061); not the number of turns of the pattern.
    pub count: usize,
    /// The turns of the pattern the places are looked for at, evenly spaced about the axis.
    pub turns: usize,
    /// The steps found on any of the copies.
    pub steps: Vec<usize>,
    /// The one of them that the row shows.
    pub shown: usize,
    /// The faces of the steps, with all their copies.
    pub faces: Vec<usize>,
    /// The step's change at the places it is measured, least and greatest (CamCraftLabs#1061).
    pub range: (f64, f64),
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
    // Puts the step `s` with the largest pattern of fewer than `below` turns that it fits. If there
    // is none, the answer is the step, with the turns where it was under the tolerance at a copy.
    let put = |by_count: &mut BTreeMap<usize, Found>, s: usize, below: usize| {
        for n in counts(&copies, faces(s)).into_iter().filter(|&n| n < below) {
            let sectors = sectors(n);
            let place = sectors.fold(middle(s));
            let found = by_count.entry(n).or_default();
            let near = |q: &V| sectors.dist(place, *q) <= reach / 2.0;
            if !found.measured.iter().any(near) {
                // Copies that differ may hold a smaller pattern (CamCraftLabs#1062). A step on the
                // same walls that is under the tolerance at a copy may be a poor sample of a step
                // of this pattern (#1061), so it waits until the steps of `n` turns are grouped.
                match fit(part, &steps[s], n) {
                    Some(Place::Differs) => continue,
                    Some(_) => return Some((s, Some(n))),
                    None => found.measured.push(place),
                }
            }
            found.steps.push(s);
            found.places.push(place);
            return None;
        }
        Some((s, None))
    };
    let mut failed: Vec<(usize, Option<usize>)> = Vec::new();
    for s in order {
        failed.extend(put(&mut by_count, s, usize::MAX));
    }
    let mut out = Vec::new();
    while let Some((n, all)) = by_count.pop_last() {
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
        for (s, under) in std::mem::take(&mut failed) {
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
                // No step of `n` turns is near: the copies where it is over the tolerance may be a
                // smaller pattern, as every second arm is (CamCraftLabs#1098).
                None if under == Some(n) => failed.extend(put(&mut by_count, s, n)),
                None => failed.push((s, under)),
            }
        }
        for gsteps in found {
            let all = stood(&gsteps, faces)
                .into_iter()
                .flat_map(|f| (0..n).map(move |k| (f, k)));
            let faces: BTreeSet<usize> = all.map(|(f, k)| copy(&copies, f, k, n)).collect();
            // The places the row claims, and the change measured at them (CamCraftLabs#1061).
            let Some(shown) = shown(field, steps, &gsteps) else {
                continue;
            };
            let (count, range) = row_places(part, steps, (&gsteps, shown), n, reach);
            out.push(Repeat {
                count,
                turns: n,
                steps: gsteps,
                shown,
                faces: faces.into_iter().collect(),
                range,
            });
        }
    }
    // A step on the faces of a repeated feature that is over the tolerance at only some of its
    // copies is one row of the feature's pattern, not a row per copy (CamCraftLabs#1163): the
    // number of places the step is measured over the tolerance at, the turns of the pattern, and
    // no spacing, as the step is not at every turn. The failed steps that stand on no repeated
    // feature go on as they were, one row each.
    let (partial, failed): (Vec<_>, Vec<_>) = failed.into_iter().partition(|&(s, _)| {
        // The step is the same on every copy of its feature and under the tolerance at only some
        // of them (`Place::Under`, CamCraftLabs#1061): the copies of one step. A step whose copies
        // differ (`Place::Differs`) is not one step on the feature, and goes on as a failed step.
        let Some(&n) = counts(&copies, faces(s)).first() else {
            return false;
        };
        faces(s)
            .iter()
            .any(|&f| copies.get(f).is_some_and(Option::is_some))
            && matches!(fit(part, &steps[s], n), Some(Place::Under))
    });
    // The steps of one pattern looked for at once, then the ones of one ring and one step.
    let mut by_turns: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (s, _) in &partial {
        if let Some(&n) = counts(&copies, faces(*s)).first() {
            by_turns.entry(n).or_default().push(*s);
        }
    }
    for (n, ids) in by_turns {
        let close = closes(&copies, n);
        let polars: Vec<_> = ids.iter().map(|&s| axis.polar(middle(s))).collect();
        // The copies of one step stand on the faces of one feature, at one height of the part:
        // the same step within the reach of one ring (as `repeat::rings`, but the places of a
        // partial pattern need not be evenly spaced, so the angle between them says nothing).
        let alike = |i: usize, x: usize| {
            one_ring(polars[i], polars[x])
                && steps_of_one(&close, faces(ids[i]), faces(ids[x]))
                && same_change(steps[ids[i]].2, steps[ids[x]].2)
        };
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for i in 0..ids.len() {
            match groups.iter_mut().find(|g| g.iter().all(|&j| alike(i, j))) {
                Some(g) => g.push(i),
                None => groups.push(vec![i]),
            }
        }
        for g in groups {
            let gsteps: Vec<usize> = g.iter().map(|&i| ids[i]).collect();
            let all = stood(&gsteps, faces)
                .into_iter()
                .flat_map(|f| (0..n).map(move |k| (f, k)));
            let row_faces: BTreeSet<usize> = all.map(|(f, k)| copy(&copies, f, k, n)).collect();
            // The places the row claims, and the change measured at them, as for the steps that
            // fit their pattern (CamCraftLabs#1061).
            let Some(shown) = shown(field, steps, &gsteps) else {
                continue;
            };
            let (count, range) = row_places(part, steps, (&gsteps, shown), n, reach);
            out.push(Repeat {
                count,
                turns: n,
                steps: gsteps,
                shown,
                faces: row_faces.into_iter().collect(),
                range,
            });
        }
    }
    // The order of the steps comes from the triangles, which say nothing about the shape.
    let largest = |r: &Repeat| r.steps.iter().map(|&s| steps[s].2).fold(0.0, f64::max);
    out.sort_by(|a, b| {
        let by_count = b.count.cmp(&a.count).then_with(|| a.faces.cmp(&b.faces));
        by_count.then(largest(b).total_cmp(&largest(a)))
    });
    let mut failed: Vec<usize> = failed.into_iter().map(|f| f.0).collect();
    failed.sort_unstable();
    (out, failed)
}

#[cfg(test)]
#[path = "ring_tests.rs"]
mod tests;
