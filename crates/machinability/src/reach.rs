//! Which lands of one side the jaws of a vise hold together (CamCraftLabs#1084), for `pair`.
//! Provenance: our own geometry (docs/decisions/1084-hold-ways.md).

use crate::pair::SOLID;

/// Positions within this (mm) count as the same.
const TOL: f64 = 1e-3;

/// The stretches without their overlaps, in order.
pub(crate) fn merged(mut all: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    all.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut out: Vec<[f64; 2]> = Vec::new();
    for [a, b] in all {
        match out.last_mut() {
            Some(last) if a <= last[1] => last[1] = last[1].max(b),
            _ => out.push([a, b]),
        }
    }
    out
}

/// The lands (each a stretch of the height) that the jaws hold together with the land `own`: of the
/// stretches round `own` that are no higher than the jaws are apart (`gap`), or that the lands fill by
/// `SOLID`, the one with the most land. Also how much land it has. The tips of fins far apart are held
/// one at a time.
pub(crate) fn reach(lands: Vec<[f64; 2]>, own: [f64; 2], gap: f64) -> ([f64; 2], f64) {
    let lands = merged(lands);
    let mut best = (own, own[1] - own[0]);
    for (i, first) in lands.iter().enumerate() {
        if first[0] > own[0] + TOL {
            break;
        }
        let mut land = 0.0;
        for last in &lands[i..] {
            land += last[1] - last[0];
            let high = last[1] - first[0];
            let near = high <= gap + TOL || land >= SOLID * high - TOL;
            if last[1] >= own[1] - TOL && near && land > best.1 + TOL {
                best = ([first[0], last[1]], land);
            }
        }
    }
    best
}
