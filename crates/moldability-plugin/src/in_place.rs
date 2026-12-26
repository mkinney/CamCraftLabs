//! Whether SolidCraft's mesh of a body is where its listed faces and edges are (CamCraftLabs#1321).
//! Provenance: our own geometry; the placements are those of SolidCraft's documented command
//! `component.list` (its schema).

use crate::direct::{Listed, v3};
use machinability::geom::{V, len, sub};
use serde_json::Value;
use std::collections::BTreeSet;

/// True when `component` and each component that holds it are where they were made, in the reply
/// `list` of `component.list` with `compact`: it leaves out the transform of a placement that is not
/// moved or turned, and a move that is not captured yet is in `pending_moves`. With `first` only the
/// first placement at each level counts, otherwise each one.
fn unmoved(list: &Value, component: u64, first: bool) -> bool {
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
        for o in placed.iter().take(if first { 1 } else { usize::MAX }) {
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

/// True when `component` has a body of this name in `list`. SolidCraft gives a body its own name at
/// the first placement of its component, and a name such as `Block (Part:2)` at each other one.
fn own_name(list: &Value, component: u64, name: &Value) -> bool {
    let components = list["components"].as_array();
    let mut all = components.into_iter().flatten();
    all.find(|c| c["id"] == component)
        .and_then(|c| c["bodies"].as_array())
        .is_some_and(|b| name.is_string() && b.contains(name))
}

/// True when one of the bodies is in a moved or turned component: its faces are in the coordinates of
/// the design and its mesh is in those of the component. The surfaces do not show every move: a
/// freeform face takes a triangle at any place, and a half pipe turned over about its axis has its
/// cylinders and flat ends on the same surfaces again. A body under its own name is at the first
/// placement of its component; the name of a copy does not say for certain which placement it is, so
/// then all of them count. `list` asks SolidCraft for `component.list` with `compact` and `bodies`,
/// only when a body is not in the design itself.
pub fn in_moved_component<E>(
    bodies: &[(Listed, f64)],
    list: impl FnOnce() -> Result<Value, E>,
) -> Result<bool, E> {
    // A mesh that does not say its component: `None`, which is refused.
    let asked: Vec<(Option<u64>, &Value)> = bodies
        .iter()
        .map(|(b, _)| (b.mesh["component"].as_u64(), &b.faces["body"]))
        .filter(|(c, _)| *c != Some(0))
        .collect();
    if asked.is_empty() {
        return Ok(false);
    }
    let list = list()?;
    let here = |c: u64, name: &Value| unmoved(&list, c, own_name(&list, c, name));
    Ok(!asked
        .iter()
        .all(|(c, name)| c.is_some_and(|c| here(c, name))))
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
