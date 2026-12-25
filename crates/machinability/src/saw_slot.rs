//! A narrow slot that a slitting saw can cut (CamCraftLabs#1294): straight, with a flat floor, open at
//! both ends, and with nothing of the part higher than its two walls. `advice` asks here; the fixes
//! are in the files of MACH-DEEP-NARROW and MACH-SMALL-FEATURE.
//! Provenance: our own geometry; the slitting saw is general shop practice. No page was read for the
//! width, the diameter or the depth of cut of a saw, so the text gives none.
//! The widest slot that gets the advice is our own number.

use crate::brep::{Brep, Face};
use crate::corners::is_concave;
use crate::geom::{Mesh, V, add, cross, dot, scale, unit};
use crate::plan::{all_vertices, range};
use crate::rules::Hit;

/// The rules of a slot that is too deep, or too narrow, for an end mill.
pub const DEEP: &str = "MACH-DEEP-NARROW";
/// A slot wider than this (mm) is not called one for a saw: our own number.
const NARROW: f64 = 6.0;
/// Directions within about 1 degree count as square to each other, and as the same.
const SQUARE: f64 = 0.02;
const ALIGN: f64 = 0.9998;
/// Distances within this (mm) count as the same.
const TOL: f64 = 1e-3;

/// The finding `h` marks the floor of such a slot.
pub fn helps((brep, mesh): (&Brep, &Mesh), h: &Hit) -> bool {
    let floor = h.faces.first().and_then(|f| brep.faces.get(*f));
    floor.is_some_and(|f| f.kind == "plane" && open(brep, mesh, f))
}

fn open(brep: &Brep, mesh: &Mesh, floor: &Face) -> bool {
    let up = unit(floor.normal);
    let Some(walls) = walls(brep, floor) else {
        return false;
    };
    let Some(first) = walls.first().map(|w| unit(w.normal)) else {
        return false;
    };
    let level = |w: &&Face| {
        let side = dot(unit(w.normal), first).abs() > ALIGN;
        w.kind == "plane" && side && dot(first, up).abs() < SQUARE
    };
    let both = walls.iter().any(|w| dot(w.normal, first) < 0.0);
    if !both || !walls.iter().all(level) {
        return false;
    }
    let across = walls.iter().map(|w| range(w, first));
    let (from, to) = across.fold((f64::MAX, f64::MIN), |a, b| (a.0.min(b.0), a.1.max(b.1)));
    if to - from > NARROW + TOL {
        return false;
    }
    // The arbor of the saw passes over the walls.
    let high = all_vertices(brep).map(|v| dot(*v, up));
    let high = high.fold(f64::MIN, f64::max);
    let over = |w: &&Face| range(w, up).1 >= high - TOL;
    // Seen from the floor, both ways along the slot are free.
    let along = unit(cross(up, first));
    let free = |v: &V| {
        let o = add(*v, scale(up, 0.05));
        !mesh.blocked(o, along) && !mesh.blocked(o, scale(along, -1.0))
    };
    walls.iter().all(over) && middles(floor).all(|m| free(&m))
}

/// The faces that stand up from the floor; None when the floor has no edge.
fn walls<'a>(brep: &'a Brep, floor: &Face) -> Option<Vec<&'a Face>> {
    let edges = brep.edges.iter().filter(|e| e.faces.contains(&floor.id));
    let mut out: Vec<&Face> = Vec::new();
    for e in edges {
        let other = e.faces.iter().find(|f| **f != floor.id)?;
        let other = brep.faces.get(*other)?;
        if is_concave(floor, other, e.mid) && !out.iter().any(|f| f.id == other.id) {
            out.push(other);
        }
    }
    Some(out)
}

/// The middle of each triangle of a face.
fn middles(f: &Face) -> impl Iterator<Item = V> + '_ {
    f.triangles.iter().filter_map(|t| {
        let at = |k: usize| f.vertices.get(t[k]).copied();
        Some(scale(add(at(0)?, add(at(1)?, at(2)?)), 1.0 / 3.0))
    })
}
