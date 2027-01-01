//! Flat walls that the side of an end mill cuts in a setup of the plan (CamCraftLabs#1639): the tool
//! runs along the wall and nothing stands over it. Such a wall may stand at any angle in plan; the
//! part is not tilted for it.
//! Provenance: our own ray casting on the mesh; that the side of an end mill cuts a wall along its
//! axis is general shop practice.

use crate::access::Access;
use crate::angles::along;
use crate::brep::{Brep, Face};
use crate::geom::{Mesh, V, add, dot, scale};
use crate::settings::Settings;

/// The rays start this far in front of the wall, in mm, or half way to the wall opposite where that
/// one is nearer, as at the root of a narrow V.
const GAP: f64 = 0.05;
/// A wall is open along a direction with this share of its area, as a face is reached (access.rs).
const OPEN: f64 = 0.98;

/// For each face of `brep`, the flat walls that are open along some directions, each part of a wall
/// along at least one of them. The room beside the wall does not count: a slot that is too narrow for
/// the tool, or the corner at the end of a wall, has its own finding, and no tilt helps there.
pub struct Cut {
    /// Open from the top or the bottom.
    pub upright: Vec<bool>,
    /// Open from there or from a side of the plan.
    pub planned: Vec<bool>,
}

/// The walls among `faces` that the side of a tool cuts: from the top or the bottom, when `s` allows
/// it, and in the setups `set` of the plan. Another side of the settings does not count: the plan cuts
/// a wall that leans from the top without it, and there the wall does lean. Only the walls that a note
/// is about are asked for, since each one costs rays. `axis` is the vertical one (`Stand::up`).
pub fn cut_by_the_side(
    (brep, axis): (&Brep, V),
    (mesh, acc): (&Mesh, &Access),
    set: &[usize],
    s: &Settings,
    faces: &dyn Fn(&Face) -> bool,
) -> Cut {
    let up = vertical(&s.directions, axis);
    let sides: Vec<V> = set
        .iter()
        .filter_map(|k| s.directions.get(*k))
        .filter(|d| !up.contains(d))
        .copied()
        .collect();
    let ways: Vec<[Vec<V>; 2]> = brep
        .faces
        .iter()
        .map(|f| {
            let wanted = f.kind == "plane" && faces(f);
            [&up, &sides].map(|all| {
                let runs = |d: &&V| wanted && along(f.normal, **d);
                all.iter().filter(runs).copied().collect()
            })
        })
        .collect();
    // The area of each face, what is open up or down, and what is open at all.
    let mut area = vec![[0.0; 3]; brep.faces.len()];
    for sample in acc.samples.iter() {
        let Some([up, sides]) = ways.get(sample.face) else {
            continue;
        };
        if up.is_empty() && sides.is_empty() {
            continue;
        }
        let ahead = |gap: f64| add(sample.p, scale(sample.n, gap));
        let free = |ways: &[V], from: V| ways.iter().any(|d| !mesh.blocked(from, *d));
        let open = |ways: &[V]| {
            free(ways, ahead(GAP))
                || !ways.is_empty()
                    && mesh
                        .hit(ahead(1e-6), sample.n)
                        .is_some_and(|(t, _)| t < 2.0 * GAP && free(ways, ahead(t / 2.0)))
        };
        let upright = open(up);
        let planned = upright || open(sides);
        if let Some(sum) = area.get_mut(sample.face) {
            sum[0] += sample.w;
            sum[1] += if upright { sample.w } else { 0.0 };
            sum[2] += if planned { sample.w } else { 0.0 };
        }
    }
    let share = |k: usize| {
        area.iter()
            .map(|a| a[0] > 0.0 && a[k] >= OPEN * a[0])
            .collect()
    };
    Cut {
        upright: share(1),
        planned: share(2),
    }
}

/// The directions of `all` that run up or down: along the axis that a part is rotated about in plan
/// (stand.rs).
fn vertical(all: &[V], axis: V) -> Vec<V> {
    let up = |d: &&V| dot(**d, axis).abs() > 0.9999;
    all.iter().filter(up).copied().collect()
}
