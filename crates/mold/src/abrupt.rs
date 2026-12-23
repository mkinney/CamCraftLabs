//! Real steps in the wall that the samples of MOLD-WALL-UNIFORM miss (CamCraftLabs#967). A short
//! step, or one only a little over the measuring tolerance, counts from two samples very near to each
//! other, and whether a pair stands so near is the luck of the samples. The samples that the other
//! rules use have their own luck, so a step that they find is kept, on a flat or a curved face.
//! Provenance: our own geometry, on the measures of `sample`.

use crate::refine::{Grid, Step, steps};
use crate::rounds::Rounds;
use crate::sample::{Field, dist};
use machinability::geom::{V, add, scale};

/// Adds to `found` the steps that the samples of `normal` show and that have no step of
/// `found` within `reach` mm. With samples as wide apart as those of `normal`, neither ones are the
/// better ones, so there a smaller step of `found` does not count: the row gives the larger change.
/// Finer samples decide the change themselves.
pub(crate) fn add_missed(
    normal: &Field,
    (taper, top, reach): (f64, f64, f64),
    rounds: &Rounds,
    found: &mut (Field, Vec<Step>),
) {
    let (field, pairs) = found;
    let middle = |f: &Field, s: &Step| scale(add(f.samples[s.0].p, f.samples[s.1].p), 0.5);
    let mids: Vec<V> = pairs.iter().map(|s| middle(field, s)).collect();
    let grid = Grid::new(mids.iter().copied().enumerate(), reach);
    let finer = field.spacing < normal.spacing;
    for step in rounds.real(normal, steps(normal, taper, top), taper, top) {
        let at = middle(normal, &step);
        let near = grid.around(at, reach);
        let there = |k: usize| dist(mids[k], at) <= reach && (finer || pairs[k].2 >= step.2);
        if near.into_iter().any(there) {
            continue;
        }
        let (i, j, change, d) = step;
        let first = field.samples.len();
        for k in [i, j] {
            field.samples.push(normal.samples[k]);
            field.ray.push(normal.ray[k]);
            field.facing.push(normal.facing[k]);
            field.back.push(normal.back[k]);
            field.ball.push(normal.ball[k]);
        }
        pairs.push((first, first + 1, change, d));
    }
}
