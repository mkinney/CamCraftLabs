//! The volume of a small pocket of trapped air, measured again on closer lines (CamCraftLabs#961):
//! a round blind hole three steps of the grid across covers four to nine of its columns, so its
//! volume on the grid can be 40 per cent off. Each square of the grid at the pocket and round it
//! gets lines of its own. A line counts where it meets a column of the pocket above the level at
//! which the pocket's air gets out, with no surface of the part between the two.
//! Provenance: our own geometry, on the columns of `air_columns` and the walls of `air_crowns`.

use crate::air_columns::{ASIDE_MM, Columns, Side, Span};
use crate::air_crowns::{Near, between, within};
use crate::air_mesh::{crossing, snap};
use machinability::geom::Tri;
use std::collections::BTreeSet;

/// A pocket with more squares than this, its rim included, is measured on the grid alone: its
/// outline is then a small share of it.
const MOST_SQUARES: usize = 1600;
/// About this many lines for a pocket, and no more than `MOST_FINER` along the side of a square.
const LINES: f64 = 6400.0;
const MOST_FINER: f64 = 8.0;
/// Air lower than this is round-off, mm.
const ROUND_MM: f64 = 1e-6;

/// The pocket of the spans `members`, which is every span that `in_room` says: its volume in mm3,
/// and the step of the lines that it was measured on. None for a large pocket, and when a line
/// does not cross the mesh as a closed surface or finds a way out that the grid did not: the
/// volume on the grid then stays.
pub(crate) fn finer(
    c: &Columns,
    near: &Near,
    side: Side,
    members: &[usize],
    in_room: impl Fn(usize) -> bool,
) -> Option<(f64, f64)> {
    let first = c.top(*members.first()?);
    let out = c.spans[*members.first()?].out;
    // The squares of the pocket's columns, and those round them.
    let mut squares: BTreeSet<[i64; 2]> = BTreeSet::new();
    for s in members {
        let p = c.top(*s);
        let at = [0, 1].map(|k| ((p[k] - first[k]) / c.step).round() as i64);
        squares.extend((0..9).map(|k| [at[0] + k / 3 - 1, at[1] + k % 3 - 1]));
    }
    if squares.len() > MOST_SQUARES {
        return None;
    }
    let finer = (LINES / squares.len() as f64).sqrt().floor();
    let finer = finer.clamp(2.0, MOST_FINER);
    let mut sum = 0.0;
    for square in squares {
        let mid = [0, 1].map(|k| first[k] + square[k] as f64 * c.step);
        // Only a triangle within a step of the square can be crossed by one of its lines, or stand
        // between a line and a column beside it.
        let (lo, hi) = (mid.map(|x| x - 1.5 * c.step), mid.map(|x| x + 1.5 * c.step));
        let tris = within(
            near.at([mid[0], mid[1], 0.0]),
            0..2,
            [lo[0], lo[1], 0.0],
            [hi[0], hi[1], 0.0],
        );
        for k in 0..(finer * finer) as usize {
            let part = [(k as f64 / finer).floor(), k as f64 % finer];
            let foot = [0, 1].map(|i| snap(mid[i] + ((part[i] + 0.5) / finer - 0.5) * c.step));
            sum += air_on(c, &tris, side, foot, out, &in_room)?;
        }
    }
    let step = c.step / finer;
    (sum > 0.0).then_some((sum * step * step, step))
}

/// The height of the pocket's air on the vertical line at `foot`, mm.
fn air_on(
    c: &Columns,
    tris: &[&Tri],
    side: Side,
    foot: [f64; 2],
    out: f64,
    in_room: &impl Fn(usize) -> bool,
) -> Option<f64> {
    let mut hits: Vec<(f64, bool)> = tris.iter().filter_map(|t| crossing(t, foot)).collect();
    hits.sort_by(|a, b| a.0.total_cmp(&b.0));
    // From below, the surface is entered, left, entered: anything else is a gap in it.
    if hits.len() % 2 == 1 || hits.iter().enumerate().any(|(i, h)| h.1 != (i % 2 == 1)) {
        return None;
    }
    let mut ends: Vec<f64> = hits.iter().map(|h| h.0).collect();
    if side == Side::Outside {
        ends.insert(0, f64::NEG_INFINITY);
        ends.push(f64::INFINITY);
    }
    // The line stands where `air_mesh::left` puts it on a tie, as the columns do.
    let here = [foot[0] + ASIDE_MM[0], foot[1] + ASIDE_MM[1]];
    let beside = c.columns_near([foot[0], foot[1], 0.0], c.step);
    let mut air = 0.0;
    for pair in ends.as_chunks::<2>().0 {
        let own = Span {
            lo: pair[0],
            hi: pair[1],
            roof: None,
            out,
        };
        if own.hi <= out + ROUND_MM {
            continue;
        }
        let joins = beside.iter().any(|(at, spans)| {
            let mut room = spans.clone().filter(|s| in_room(*s)).peekable();
            if room.peek().is_none() {
                return false;
            }
            let walls = between(tris, here, *at);
            room.any(|s| {
                Columns::level(&own, &c.spans[s], &walls).is_some_and(|z| z > out + ROUND_MM)
            })
        });
        if joins {
            // Open upward: a way out between the columns.
            if own.hi == f64::INFINITY {
                return None;
            }
            air += own.hi - out.max(own.lo);
        }
    }
    Some(air)
}
