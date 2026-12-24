//! A wall step that is over the tolerance at only some copies of a repeated feature: one row with
//! the number of places, and only the faces of those places (CamCraftLabs#1163).
//! Provenance: our own rule; no outside source.

use crate::copies::{Place, SAME_MM, claims, counts, fit, shown, square_change};
use crate::refine::{Grid, Step};
use crate::repeat::{closes, copy, one_ring, same_change, steps_of_one};
use crate::ring::{Part, Repeat};
use crate::sample::dist;
use machinability::geom::{V, add, scale};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;

/// Added to the change of a step (mm) when its copies are looked at, so that rounding does not choose
/// between a copy that is under the tolerance and one that differs. Far below any measure.
const TIE_MM: f64 = 1e-5;

/// A row of a step at some copies of its feature.
struct Row {
    repeat: Repeat,
    /// Where the step is over the tolerance: the middle of each of its samples, turned onto every
    /// place that the row claims.
    at: Vec<V>,
}

/// The steps of the part, seen from the copies of their faces.
struct Look<'a> {
    part: Part<'a>,
    steps: &'a [Step],
    reach: f64,
}

impl Look<'_> {
    fn faces(&self, s: usize) -> [usize; 2] {
        [self.steps[s].0, self.steps[s].1].map(|i| self.part.2.samples[i].face)
    }

    fn middle(&self, s: usize) -> V {
        let [a, b] = [self.steps[s].0, self.steps[s].1].map(|i| self.part.2.samples[i].p);
        scale(add(a, b), 0.5)
    }

    /// The change of a step, as the samples of a row are compared.
    fn change(&self, s: usize) -> f64 {
        square_change(self.part.2, &self.steps[s])
    }

    /// True for a face with copies about the axis. A face alone does not tell one copy from another.
    fn repeated(&self, face: usize) -> bool {
        self.part.3.get(face).is_some_and(Option::is_some)
    }

    /// The turns of the feature of the step `s`, when the step stands on the same walls at every
    /// copy and is under the tolerance at some (`Place::Under`, CamCraftLabs#1061). Copies that
    /// differ are not one step on the feature.
    fn turns(&self, s: usize) -> Option<usize> {
        let faces = self.faces(s);
        let n = *counts(self.part.3, faces).first()?;
        // A copy whose wall is off by just the tolerance is under it, whichever way it rounds.
        let (i, j, change, d) = self.steps[s];
        let step = (i, j, change + TIE_MM, d);
        let under = || matches!(fit(self.part, &step, n), Some(Place::Under));
        (faces.iter().any(|&f| self.repeated(f)) && under()).then_some(n)
    }

    /// The steps `ids` of `n` turns in groups of one step each: one height and distance from the
    /// axis, one feature and one change. The angle between two places says nothing here.
    fn groups(&self, ids: &[usize], n: usize) -> Vec<Vec<usize>> {
        let close = closes(self.part.3, n);
        let polar = |s: usize| self.part.1.polar(self.middle(s));
        let alike = |a: usize, b: usize| {
            one_ring(polar(a), polar(b))
                && steps_of_one(&close, self.faces(a), self.faces(b))
                && same_change(self.steps[a].2, self.steps[b].2)
        };
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for &s in ids {
            match groups.iter_mut().find(|g| g.iter().all(|&t| alike(s, t))) {
                Some(g) => g.push(s),
                None => groups.push(vec![s]),
            }
        }
        groups
    }

    /// The row of the steps `group`, and the steps of it that stand at none of the places that the
    /// row claims. The faces are those of the claimed places only: the other copies are within the
    /// limit.
    fn row(&self, group: &[usize], n: usize) -> Option<(Row, Vec<usize>)> {
        let shown = shown(self.part.2, self.steps, group)?;
        let (step, turns, range) = claims(self.part, self.steps, (group, shown), n, self.reach)?;
        let on = [step.0, step.1].map(|i| self.part.2.samples[i].face);
        // The faces that tell the copies apart, each with the turn it stands at.
        let mut turn_of: BTreeMap<usize, usize> = BTreeMap::new();
        let mut faces: BTreeSet<usize> = BTreeSet::new();
        for (k, f) in turns.iter().flat_map(|&k| on.map(|f| (k, f))) {
            let there = copy(self.part.3, f, k, n);
            faces.insert(there);
            if self.repeated(f) {
                turn_of.entry(there).or_insert(k);
            }
        }
        let (mut steps, mut rest, mut at) = (Vec::new(), Vec::new(), Vec::new());
        for &s in group {
            let Some(&from) = self.faces(s).iter().find_map(|f| turn_of.get(f)) else {
                rest.push(s);
                continue;
            };
            steps.push(s);
            faces.extend(self.faces(s));
            let turned = |&to: &usize| {
                let angle = TAU * (to as f64 - from as f64) / n as f64;
                self.part.1.turned(self.middle(s), angle)
            };
            at.extend(turns.iter().map(turned));
        }
        let repeat = Repeat {
            count: turns.len(),
            turns: n,
            steps,
            shown,
            faces: faces.into_iter().collect(),
            range,
        };
        Some((Row { repeat, at }, rest))
    }

    /// The steps of `ids` that are another sample of the step of `row`: within reach of it at a
    /// place that the row claims, as failed steps are one place in `walls`, and no larger than the
    /// row says.
    fn samples_of(&self, row: &Row, ids: &[usize]) -> Vec<usize> {
        let grid = Grid::new(row.at.iter().copied().enumerate(), self.reach);
        let most = self.change(row.repeat.shown) + SAME_MM;
        let joins = |s: usize| {
            let p = self.middle(s);
            let near = |k: usize| dist(p, row.at[k]) <= self.reach;
            self.change(s) <= most && grid.around(p, self.reach).into_iter().any(near)
        };
        ids.iter().copied().filter(|&s| joins(s)).collect()
    }

    /// True when every step of `other` is a sample of the step of `row`.
    fn all_of(&self, row: &Row, other: &Repeat) -> bool {
        self.samples_of(row, &other.steps).len() == other.steps.len()
    }

    /// True when the partial row `other` claims no place that `row` does not.
    fn holds(&self, row: &Row, other: &Row) -> bool {
        let near = |p: &V| row.at.iter().any(|q| dist(*p, *q) <= self.reach);
        self.all_of(row, &other.repeat) && other.at.iter().all(near)
    }

    /// As [`Look::holds`], for a row of a whole pattern: its faces are those of its places.
    fn holds_pattern(&self, row: &Row, other: &Repeat) -> bool {
        let known = |f: &usize| row.repeat.faces.contains(f);
        other.faces.iter().all(known) && self.all_of(row, other)
    }

    /// The steps `more` join the row. Each is over the tolerance on the faces it was found on.
    fn join(&self, row: &mut Row, more: Vec<usize>) {
        let faces = &mut row.repeat.faces;
        faces.extend(more.iter().flat_map(|&s| self.faces(s)));
        faces.sort_unstable();
        faces.dedup();
        row.repeat.steps.extend(more);
    }
}

/// Puts the steps of `failed` that are over the tolerance at two or more, but not all, copies of
/// their feature in rows of their own in `rows`, and returns the other ones. A sample of such a step
/// that failed in another way, or fitted a smaller pattern, joins the row; a step at one place stays
/// a failed step, on the faces it was found on.
pub(crate) fn add_partial(
    part: Part,
    steps: &[Step],
    reach: f64,
    failed: Vec<usize>,
    rows: &mut Vec<Repeat>,
) -> Vec<usize> {
    let look = Look { part, steps, reach };
    let mut by_turns: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut rest = Vec::new();
    for s in failed {
        match look.turns(s) {
            Some(n) => by_turns.entry(n).or_default().push(s),
            None => rest.push(s),
        }
    }
    let mut partial: Vec<Row> = Vec::new();
    for (n, ids) in by_turns {
        let mut groups = look.groups(&ids, n);
        while let Some(group) = groups.pop() {
            match look.row(&group, n) {
                Some((row, others)) if row.repeat.count >= 2 && !row.repeat.steps.is_empty() => {
                    partial.push(row);
                    if !others.is_empty() {
                        groups.push(others);
                    }
                }
                _ => rest.extend(group),
            }
        }
    }
    // The row with the most places first, and of those the largest step, so that others join it.
    let change = |r: &Row| look.change(r.repeat.shown);
    partial.sort_by(|a, b| {
        let by_count = b.repeat.count.cmp(&a.repeat.count);
        let by_change = by_count.then(change(b).total_cmp(&change(a)));
        by_change.then_with(|| a.repeat.faces.cmp(&b.repeat.faces))
    });
    let mut done: Vec<Repeat> = Vec::new();
    while !partial.is_empty() {
        let mut row = partial.remove(0);
        let (held, kept): (Vec<Row>, Vec<Row>) =
            partial.into_iter().partition(|r| look.holds(&row, r));
        partial = kept;
        let (whole, kept): (Vec<Repeat>, Vec<Repeat>) = std::mem::take(rows)
            .into_iter()
            .partition(|r| look.holds_pattern(&row, r));
        *rows = kept;
        let mut more = look.samples_of(&row, &rest);
        rest.retain(|s| !more.contains(s));
        more.extend(held.into_iter().flat_map(|r| r.repeat.steps));
        more.extend(whole.into_iter().flat_map(|r| r.steps));
        look.join(&mut row, more);
        done.push(row.repeat);
    }
    rows.extend(done);
    rest
}
