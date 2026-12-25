//! A wall step that is over the tolerance at only some copies of a repeated feature: one row with
//! the number of places, and only the faces of those places (CamCraftLabs#1163).
//! Provenance: our own rule; no outside source.

use crate::copies::{Place, SAME_MM, claims, counts, fit, shown, wall_at, wall_tol};
use crate::refine::{Grid, Step, tolerance};
use crate::repeat::{closes, copy, one_ring, same_change, steps_of_one};
use crate::ring::{Part, Repeat};
use crate::sample::dist;
use machinability::geom::{V, add, dot, scale, sub};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;

mod readings;
use readings::{level, same_part};

/// Added to the change of a step (mm) when its copies are looked at, so that rounding does not choose
/// between a copy that is under the tolerance and one that differs. Far below any measure.
const TIE_MM: f64 = 1e-5;
/// Two samples of one step can be further apart than the reach where the samples of a wide feature
/// leave a gap. Up to this many times the reach, the step is measured between them (our own choice).
const GAP: f64 = 3.0;
/// The step is measured at least once in this many mm of a gap (our own choice, as the samples).
const GAP_MM: f64 = 1.0;
/// A sample of a step, turned by `k` of the even turns of its row, at the turn `turn` of the feature.
struct Spot {
    p: V,
    turn: usize,
    step: usize,
    k: usize,
}

/// A row of a step at some copies of its feature.
struct Row {
    repeat: Repeat,
    /// The largest change that the row was made with (`Look::change`).
    most: f64,
    /// The thinner and the thicker wall of the step that the row was made with (`Look::walls`).
    walls: [f64; 2],
    /// The turns of the feature that the row claims as places.
    claimed: Vec<usize>,
    /// The turn that each face with copies stands at, for the faces that the step stands on.
    turn_of: BTreeMap<usize, usize>,
    /// Where the step is over the tolerance: each of its samples, turned onto every place that the
    /// row claims.
    at: Vec<Spot>,
}

/// The steps of the part, seen from the copies of their faces.
struct Look<'a> {
    part: Part<'a>,
    steps: &'a [Step],
    reach: f64,
    /// The faces that have a sample whose ray meets the other side squarely: no ramps.
    level: BTreeSet<usize>,
}

impl Look<'_> {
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
    /// row claims, or at another part of the wall. The faces are those of the claimed places only: the other copies are within the
    /// limit.
    fn row(&self, group: &[usize], n: usize) -> Option<(Row, Vec<usize>)> {
        let shown = shown(self.part.2, self.steps, group)?;
        let (step, turns, range) = claims(self.part, self.steps, (group, shown), n, self.reach)?;
        let on = [step.0, step.1].map(|i| self.part.2.samples[i].face);
        let there = |k: usize| on.map(|f| copy(self.part.3, f, k, n));
        let mut row = Row {
            repeat: Repeat {
                count: turns.len(),
                turns: n,
                steps: Vec::new(),
                shown,
                faces: turns.iter().flat_map(|&k| there(k)).collect(),
                range,
            },
            most: self.change(shown),
            walls: self.walls(shown),
            claimed: turns,
            turn_of: BTreeMap::new(),
            at: Vec::new(),
        };
        self.learn(&mut row, on, 0);
        let claimed = |s: usize| self.turn(&row, s).is_some_and(|k| row.claimed.contains(&k));
        let of_row = |&&s: &&usize| claimed(s) && same_part(self.walls(s), row.walls);
        let (steps, rest): (Vec<usize>, Vec<usize>) = group.iter().partition(of_row);
        self.join(&mut row, steps);
        Some((row, rest))
    }

    /// The turn of the place that the step `s` stands at, from its faces.
    fn turn(&self, row: &Row, s: usize) -> Option<usize> {
        let turns = self.faces(s).map(|f| row.turn_of.get(&f).copied());
        let claimed = |k: &usize| row.claimed.contains(k);
        let mut all = turns.iter().flatten().copied();
        turns.into_iter().flatten().find(claimed).or(all.next())
    }

    /// The step of `row` stands on `faces` at the turn `from`, so it stands on their copies at the
    /// other turns. A face that the row knows keeps its turn, and a face whose copies are not at
    /// these turns tells no turn.
    fn learn(&self, row: &mut Row, faces: [usize; 2], from: usize) {
        let n = row.repeat.turns;
        let turned = |f: usize, k: usize| copy(self.part.3, f, (k + n - from) % n, n);
        for f in faces {
            if !row.turn_of.contains_key(&f) && turned(f, from + 1) != f {
                row.turn_of.extend((0..n).map(|k| (turned(f, k), k)));
            }
        }
    }

    /// The place of the row that is nearest to `p`, within `reach`.
    fn near<'r>(&self, row: &'r Row, grid: &Grid, p: V, reach: f64) -> Option<&'r Spot> {
        let around = grid.around(p, reach).into_iter();
        let near = around.map(|k| (dist(p, row.at[k].p), k));
        let near = near.filter(|x| x.0 <= reach);
        let near = near.min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        near.map(|x| &row.at[x.1])
    }

    /// The place of the row that a sample at `p` belongs to: one within reach, or one that the step
    /// runs on from as far as `p`.
    fn place_of<'r>(&self, row: &'r Row, grid: &Grid, p: V) -> Option<&'r Spot> {
        let near = self.near(row, grid, p, GAP * self.reach)?;
        let runs = || self.runs(row.repeat.turns, near, sub(p, near.p));
        (dist(p, near.p) <= self.reach || runs()).then_some(near)
    }

    /// True when the step is measured, on the same faces and with the same walls, all along `way`
    /// from the place `from`. The other sample can stand on the other side of the wall, so the part
    /// of `way` through the wall does not count, up to the reach.
    fn runs(&self, n: usize, from: &Spot, way: V) -> bool {
        let (mesh, axis, field, copies) = self.part;
        let step = &self.steps[from.step];
        let angle = TAU * from.k as f64 / n as f64;
        let out = axis.along(field.samples[step.0].n, angle);
        let through = dot(way, out);
        if through.abs() > self.reach {
            return false;
        }
        let way = sub(way, scale(out, through));
        let wall = |i: usize, part: f64| {
            let sm = &field.samples[i];
            let p = add(axis.turned(sm.p, angle), scale(way, part));
            let face = copy(copies, sm.face, from.k, n);
            let there = wall_at(mesh, p, axis.along(sm.n, angle), face)?;
            ((there - field.wall(i)?).abs() <= wall_tol(step)).then_some(there)
        };
        let times = (dist(way, [0.0; 3]) / GAP_MM).ceil().max(1.0) as usize;
        (1..=times).all(|m| {
            let part = m as f64 / times as f64;
            let walls = wall(step.0, part).zip(wall(step.1, part));
            walls.is_some_and(|(a, b)| (a - b).abs() > tolerance(a.min(b)))
        })
    }

    fn grid(&self, row: &Row) -> Grid {
        Grid::new(row.at.iter().map(|x| x.p).enumerate(), self.reach)
    }

    /// True when the change of the step `s` is no larger than that of the step of `row`, or so little
    /// larger that it is the same step, as for a whole pattern in `ring`. The row then shows that
    /// sample.
    fn no_larger(&self, row: &Row, s: usize) -> bool {
        let change = self.change(s);
        change <= row.most + SAME_MM || same_change(change, row.most)
    }

    /// True when the step `s` can be a sample of the step of `row`: at the same part of the wall, and
    /// no larger.
    fn within(&self, row: &Row, s: usize) -> bool {
        self.no_larger(row, s) && same_part(self.walls(s), row.walls)
    }

    /// True when the partial row `other` is the step of `row` further along the same places: it is at
    /// the same part of the wall, its steps are no larger, and each place that it claims is a place of
    /// the row. The walls are those of the rows: on a curved wall, a single sample can be off them.
    fn holds(&self, row: &Row, grid: &Grid, other: &Row) -> bool {
        let touches = |k: &usize| {
            let mut there = other.at.iter().filter(|x| x.turn == *k);
            there.any(|x| self.place_of(row, grid, x.p).is_some())
        };
        let steps = &other.repeat.steps;
        same_part(other.walls, row.walls)
            && steps.iter().all(|&s| self.no_larger(row, s))
            && other.claimed.iter().all(touches)
    }

    /// As [`Look::holds`], for a row of a whole pattern: each of its even turns is a place. A larger
    /// pattern keeps its row, which names its spacing.
    fn holds_pattern(&self, row: &Row, grid: &Grid, other: &Repeat) -> bool {
        // All the turns of one sample: those of different samples can start on different copies, and
        // then none asks for the copy that the row does not claim.
        let every = |&s: &usize| {
            let turned = |k: usize| TAU * k as f64 / other.turns as f64;
            let mut there = (0..other.turns).map(|k| self.part.1.turned(self.middle(s), turned(k)));
            there.all(|p| self.place_of(row, grid, p).is_some())
        };
        let fits = |&s: &usize| self.change(s) <= row.most + SAME_MM;
        same_part(self.walls(other.shown), row.walls)
            && other.steps.iter().all(fits)
            && other.steps.iter().any(every)
    }

    /// The steps `more` join the row. Each is over the tolerance on the faces it was found on. Its
    /// place, turned onto every place that the row claims, is a place of the step too, so the row
    /// follows a step along the whole width of its feature, as failed steps chain in `walls`. A step
    /// on a copy that the row does not claim adds no place.
    fn join(&self, row: &mut Row, more: Vec<usize>) {
        let (n, grid) = (row.repeat.turns, self.grid(row));
        for &s in &more {
            let p = self.middle(s);
            let known = self.turn(row, s);
            let near = || self.place_of(row, &grid, p).map(|x| x.turn);
            let Some(from) = known.or_else(near) else {
                continue;
            };
            if !row.claimed.contains(&from) {
                continue;
            }
            self.learn(row, self.faces(s), from);
            for &to in &row.claimed {
                let k = (to + n - from) % n;
                let p = self.part.1.turned(p, TAU * k as f64 / n as f64);
                row.at.push(Spot {
                    p,
                    turn: to,
                    step: s,
                    k,
                });
            }
        }
        let faces = &mut row.repeat.faces;
        faces.extend(more.iter().flat_map(|&s| self.faces(s)));
        faces.sort_unstable();
        faces.dedup();
        row.repeat.steps.extend(more);
    }

    /// Everything that is the step of `row` joins it, until nothing more does: failed steps of
    /// `rest` within reach at a place that the row claims, the rows of `partial` and the whole
    /// patterns of `rows`.
    fn gather(
        &self,
        row: &mut Row,
        rest: &mut Vec<usize>,
        partial: &mut Vec<Row>,
        rows: &mut Vec<Repeat>,
    ) {
        loop {
            let grid = self.grid(row);
            let sample = |s: &mut usize| {
                self.within(row, *s) && self.place_of(row, &grid, self.middle(*s)).is_some()
            };
            let mut more: Vec<usize> = rest.extract_if(.., sample).collect();
            let held = partial.extract_if(.., |r| self.holds(row, &grid, r));
            let mut held: Vec<Repeat> = held.map(|r| r.repeat).collect();
            held.extend(rows.extract_if(.., |r| self.holds_pattern(row, &grid, r)));
            if more.is_empty() && held.is_empty() {
                break;
            }
            // Each place of a row that joins is a place of this one, so its faces are too.
            for other in held {
                more.extend(other.steps);
                row.repeat.faces.extend(other.faces);
            }
            self.join(row, more);
        }
        // The row shows its largest sample, and its range goes up to it.
        let repeat = &mut row.repeat;
        if let Some(s) = shown(self.part.2, self.steps, &repeat.steps) {
            repeat.shown = s;
            repeat.range.1 = repeat.range.1.max(self.steps[s].2);
        }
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
    let look = Look {
        part,
        steps,
        reach,
        level: level(part.2),
    };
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
        look.gather(&mut row, &mut rest, &mut partial, rows);
        done.push(row.repeat);
    }
    rows.extend(done);
    rest
}
