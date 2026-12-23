//! MOLD-WALL-VAR (CamCraftLabs#649): the taper that the required draft gives a wall along the pull,
//! which is not variation.
//! Provenance: our own geometry.

use super::{ALONG, Part, Wall};
use crate::draft::is_inside;
use machinability::geom::{V, dot};
use std::collections::BTreeMap;

/// The wall measures `walls` (sample, thickness) with the range that required draft explains. A
/// wall whose two skins run along the pull may taper by the draft that both need together; only
/// the taper it has counts, and what goes beyond the need stays variation.
pub(super) fn drafted(p: &Part, walls: &[(usize, f64, V)]) -> Vec<Wall> {
    let (field, pull) = (p.field, p.settings.pull);
    let height = |i: usize| dot(field.samples[i].p, pull);
    // The two faces of the wall at a sample, when both run along the pull.
    let sides = |i: usize| {
        let (a, b) = (field.samples[i].face, field.ray[i]?.1);
        let along = |n: V| dot(n, pull).abs() <= ALONG;
        (along(field.samples[i].n) && along(field.back[i])).then_some((a.min(b), a.max(b)))
    };
    // For each pair of faces: the ends of their wall along the pull.
    let mut ends: BTreeMap<(usize, usize), (f64, f64)> = BTreeMap::new();
    for &(i, _, _) in walls {
        if let Some(key) = sides(i) {
            let e = ends.entry(key).or_insert((f64::MAX, f64::MIN));
            *e = (e.0.min(height(i)), e.1.max(height(i)));
        }
    }
    // The taper in mm per mm of height that the draft of each pair's two faces may give.
    let need = |f: usize| {
        let core = is_inside(p.mesh, field, &field.of_face(f), pull);
        p.needs
            .face(core, p.settings.textured(f))
            .to_radians()
            .tan()
    };
    let most: BTreeMap<(usize, usize), f64> = ends
        .keys()
        .map(|&(a, b)| ((a, b), need(a) + need(b)))
        .collect();
    let lean = |n: V| dot(n, pull).clamp(-1.0, 1.0).asin().tan();
    walls
        .iter()
        .map(|&(i, t, _)| {
            let even = Wall {
                sample: i,
                t,
                lo: t,
                hi: t,
            };
            let Some(key) = sides(i) else { return even };
            let (Some((low, high)), Some(most)) = (ends.get(&key), most.get(&key)) else {
                return even;
            };
            // Two skins that both look up make a wall that gets thinner upward.
            let slope = -(lean(field.samples[i].n) + lean(field.back[i])).clamp(-most, *most);
            let (a, b) = (
                t + slope * (low - height(i)),
                t + slope * (high - height(i)),
            );
            Wall {
                sample: i,
                t,
                lo: a.min(b),
                hi: a.max(b),
            }
        })
        .collect()
}
