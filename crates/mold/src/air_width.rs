//! How wide a pocket of trapped air is, from the walls round it and not from the grid
//! (CamCraftLabs#1218): a level line through a point of the air, turned to where it is shortest
//! between two walls. The walls are cut at one height, so it does not matter how a face is divided.
//! Provenance: our own geometry.

use crate::air_crowns::{MARGIN, Near};
use machinability::geom::{Tri, V};

/// A pocket narrower than this many grid steps is one that the grid cannot measure: a width on the
/// grid is good to one step (docs/decisions/961-trapped-air.md). Not more than `MARGIN`, or a wall
/// could be missed.
pub(crate) const NARROW_STEPS: f64 = 2.0;
/// The level line is tried at this many angles over half a turn. The one nearest to square across
/// a rib is 5 degrees off at most, and so 0.4 per cent too long.
const ANGLES: usize = 18;

/// The width at which half of the air stands in narrower places, mm. Each place is a point half
/// way up the air of a column, with the height of that air. A width of `NARROW_STEPS` or more is
/// only known to be that. None when there is no air.
pub(crate) fn typical_width(
    near: &Near,
    step: f64,
    places: impl Iterator<Item = (V, f64)>,
) -> Option<f64> {
    let mut widths: Vec<(f64, f64)> = places
        .map(|(p, air)| (width_at(near.at(p), p, MARGIN * step), air))
        .collect();
    widths.sort_by(|a, b| a.0.total_cmp(&b.0));
    let half = widths.iter().map(|w| w.1).sum::<f64>() / 2.0;
    let mut sum = 0.0;
    let mut upto = widths.iter().skip_while(|w| {
        sum += w.1;
        sum < half
    });
    upto.next().map(|w| w.0)
}

/// The shortest level line through `p` between two walls. A side with no wall within `reach`
/// counts as `reach`.
fn width_at(near: &[&Tri], p: V, reach: f64) -> f64 {
    let walls: Vec<[[f64; 2]; 2]> = near.iter().filter_map(|t| level_cut(t, p)).collect();
    let across = |k: usize| {
        let (sin, cos) = (std::f64::consts::PI * k as f64 / ANGLES as f64).sin_cos();
        let (mut ahead, mut behind) = (reach, reach);
        for [a, b] in &walls {
            // Beside the line, and along it.
            let turn = |q: &[f64; 2]| [cos * q[1] - sin * q[0], cos * q[0] + sin * q[1]];
            let (a, b) = (turn(a), turn(b));
            if (a[0] < 0.0) == (b[0] < 0.0) {
                continue;
            }
            let at = a[1] + (b[1] - a[1]) * a[0] / (a[0] - b[0]);
            if at >= 0.0 {
                ahead = ahead.min(at);
            } else {
                behind = behind.min(-at);
            }
        }
        ahead + behind
    };
    (0..ANGLES).map(across).fold(f64::MAX, f64::min)
}

/// The line where the triangle crosses the height of `p`, seen from above and from `p`.
fn level_cut(t: &Tri, p: V) -> Option<[[f64; 2]; 2]> {
    let v = [t.a, t.b, t.c];
    let mut ends = [(0, 1), (1, 2), (2, 0)].into_iter().filter_map(|(a, b)| {
        let (a, b) = (v[a], v[b]);
        ((a[2] < p[2]) != (b[2] < p[2])).then(|| {
            let k = (p[2] - a[2]) / (b[2] - a[2]);
            [0, 1].map(|i| a[i] + k * (b[i] - a[i]) - p[i])
        })
    });
    Some([ends.next()?, ends.next()?])
}
