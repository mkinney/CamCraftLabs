//! Level roof below the opening, and what a board under the master closes (CamCraftLabs#961).
//! Air rises; along a level roof it does not move, so bubbles can stay under one though no pocket
//! is there. With the master on a board, the space that silicone could only reach from under the
//! board gets no silicone at all.
//! Provenance: our own geometry, on the columns of `air_columns`.

use crate::air_columns::Columns;
use crate::air_crowns::Near;
use crate::air_mesh::crossing;
use std::collections::BTreeSet;

/// A roof is level when its normal leans by no more than this from straight up or down (the sine
/// of the angle: 0.6 degrees, 1 mm in 100 mm). Our own cut: a flat face is exact in the mesh.
const LEVEL: f64 = 0.01;
/// Two heights closer than this are one, mm.
const SAME_MM: f64 = 1e-6;
const MM2_PER_CM2: f64 = 100.0;

/// The level roof over the spans that hold liquid and that `skip` does not take out: its area in
/// cm2, good to one step of the grid along its outline, and its faces.
pub(crate) fn level_roof(
    c: &Columns,
    near: &Near,
    skip: impl Fn(usize) -> bool,
) -> (f64, Vec<usize>) {
    let mut faces = BTreeSet::new();
    let mut columns = 0usize;
    for (s, span) in c.spans.iter().enumerate() {
        let Some(face) = span.roof else { continue };
        // No liquid comes here, or none stands here.
        if span.out == f64::NEG_INFINITY || span.hi - span.lo <= SAME_MM || skip(s) {
            continue;
        }
        let [x, y, top] = c.top(s);
        let level = near.at([x, y, top]).iter().any(|t| {
            let flat = t.n[0].hypot(t.n[1]) <= LEVEL;
            flat && crossing(t, [x, y]).is_some_and(|(z, _)| (z - top).abs() <= SAME_MM)
        });
        if level {
            columns += 1;
            faces.insert(face);
        }
    }
    let area = columns as f64 * c.step * c.step / MM2_PER_CM2;
    (area, faces.into_iter().collect())
}

/// The spans with no way out that the board closes: those joined to a span that starts on the
/// board at `floor`. A closed void inside the part is joined to none of them.
pub(crate) fn on_board(c: &Columns, floor: f64) -> Vec<bool> {
    let shut = |s: usize| c.spans[s].out == f64::NEG_INFINITY;
    let mut found = vec![false; c.spans.len()];
    let mut todo: Vec<usize> = (0..c.spans.len())
        .filter(|s| shut(*s) && c.spans[*s].lo == floor)
        .collect();
    for s in &todo {
        found[*s] = true;
    }
    while let Some(s) = todo.pop() {
        for (o, _) in c.next(s) {
            if shut(o) && !found[o] {
                found[o] = true;
                todo.push(o);
            }
        }
    }
    found
}
