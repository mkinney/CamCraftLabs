//! Whether SolidCraft's mesh of a body is where its listed faces and edges are (CamCraftLabs#1321).
//! Provenance: our own geometry; the placements are those of SolidCraft's documented command
//! `component.list` (its schema).

use crate::direct::{Listed, v3};
use machinability::geom::{V, len, sub};
use serde_json::Value;
use std::collections::BTreeSet;

/// True when `component` and each component that holds it are where they were made, in the reply
/// `list` of `component.list` with `compact`: it leaves out the transform of a placement that is not
/// moved or turned, and a move that is not captured yet is in `pending_moves`. A component that is
/// placed more than once counts as moved when one of its placements is.
fn unmoved(list: &Value, component: u64) -> bool {
    let (Some(components), Some(pending)) = (
        list["components"].as_array(),
        list["pending_moves"].as_array(),
    ) else {
        return false;
    };
    let (mut open, mut seen) = (vec![component], BTreeSet::new());
    while let Some(id) = open.pop() {
        // The design itself has no placement.
        if id == 0 || !seen.insert(id) {
            continue;
        }
        let own = components.iter().find(|c| c["id"] == id);
        let Some(placed) = own.and_then(|c| c["occurrences"].as_array()) else {
            return false;
        };
        for o in placed {
            let Some(parent) = o["parent"].as_u64() else {
                return false;
            };
            if !o["transform"].is_null() || pending.contains(&o["id"]) {
                return false;
            }
            open.push(parent);
        }
        if placed.is_empty() {
            return false;
        }
    }
    true
}

/// True when one of the bodies is in a moved or turned component: its faces are in the coordinates of
/// the design and its mesh is in those of the component. The surfaces do not show every move: a
/// freeform face takes a triangle at any place, and a half pipe turned over about its axis has its
/// cylinders and flat ends on the same surfaces again. `list` asks SolidCraft for `component.list`,
/// only when a body is not in the design itself.
pub fn in_moved_component<E>(
    bodies: &[(Listed, f64)],
    list: impl FnOnce() -> Result<Value, E>,
) -> Result<bool, E> {
    // A mesh that does not say its component: `None`, which is refused.
    let asked: Vec<Option<u64>> = bodies
        .iter()
        .map(|(b, _)| b.mesh["component"].as_u64())
        .filter(|c| *c != Some(0))
        .collect();
    if asked.is_empty() {
        return Ok(false);
    }
    let list = list()?;
    Ok(!asked.iter().all(|c| c.is_some_and(|c| unmoved(&list, c))))
}

/// True when each end of the listed edges is a corner of the mesh: a second look at a freeform part,
/// without SolidCraft's placements. It shows a shift, and not every turn: a turn can bring the ends
/// to other corners. False too when no edge has an end: then nothing says where the part is.
pub(crate) fn in_place(edges: &[Value], corners: &[V], near: f64) -> bool {
    let mut by_x: Vec<&V> = corners.iter().collect();
    by_x.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let met = |p: V| {
        let from = by_x.partition_point(|c| c[0] < p[0] - near);
        by_x[from..]
            .iter()
            .take_while(|c| c[0] <= p[0] + near)
            .any(|c| len(sub(**c, p)) <= near)
    };
    let mut ends = edges
        .iter()
        .flat_map(|e| [v3(&e["start"]), v3(&e["end"])])
        .flatten()
        .peekable();
    ends.peek().is_some() && ends.all(met)
}
