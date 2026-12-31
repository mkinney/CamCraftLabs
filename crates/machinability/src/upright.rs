//! Flat walls that the side of an end mill cuts in a setup of the plan (CamCraftLabs#1639): the tool
//! runs along the wall and nothing stands over it. Such a wall may be turned in plan by any angle;
//! the part is not tilted for it.
//! Provenance: our own ray casting on the mesh; that the side of an end mill cuts a wall along its
//! axis is general shop practice.

use crate::access::Access;
use crate::angles::along;
use crate::brep::Brep;
use crate::geom::{Mesh, V, add, dot, scale};
use crate::settings::Settings;

/// The rays start this far in front of the wall, in mm.
const GAP: f64 = 0.05;
/// A wall is open along a direction with this share of its area, as a face is reached (access.rs).
const OPEN: f64 = 0.98;

/// For each face of `brep`: true for a flat wall that is open along `directions`, each part of it
/// along at least one of them. The room beside the wall does not count: a slot that is too narrow
/// for the tool, or the corner at the end of a wall, has its own finding, and no tilt helps there.
pub fn cut_by_the_side(brep: &Brep, mesh: &Mesh, acc: &Access, directions: &[V]) -> Vec<bool> {
    let ways: Vec<Vec<V>> = brep
        .faces
        .iter()
        .map(|f| {
            let runs = |d: &&V| f.kind == "plane" && along(f.normal, **d);
            directions.iter().filter(runs).copied().collect()
        })
        .collect();
    let mut area = vec![(0.0, 0.0); brep.faces.len()];
    for sample in &acc.samples {
        let Some(ways) = ways.get(sample.face).filter(|w| !w.is_empty()) else {
            continue;
        };
        let from = add(sample.p, scale(sample.n, GAP));
        let open = ways.iter().any(|d| !mesh.blocked(from, *d));
        if let Some((all, seen)) = area.get_mut(sample.face) {
            *all += sample.w;
            *seen += if open { sample.w } else { 0.0 };
        }
    }
    let cut = |(all, seen): &(f64, f64)| *all > 0.0 && *seen >= OPEN * all;
    area.iter().map(cut).collect()
}

/// The directions `up` and those of the setups `set`. Another side of the settings does not count: the
/// plan cuts a wall that leans from the top without it, and there the wall does lean.
pub fn in_the_plan(up: &[V], set: &[usize], s: &Settings) -> Vec<V> {
    let planned = set.iter().filter_map(|k| s.directions.get(*k));
    up.iter().chain(planned).copied().collect()
}

/// The directions of `all` that run up or down: the axis that a part is turned about in plan
/// (frame.rs).
pub fn vertical(all: &[V]) -> Vec<V> {
    let up = |d: &&V| dot(**d, [0.0, 0.0, 1.0]).abs() > 0.9999;
    all.iter().filter(up).copied().collect()
}
