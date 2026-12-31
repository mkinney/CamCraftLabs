//! The closed hollows of a solid (CamCraftLabs#1630): ISO 10303-42 writes them as further shells of a
//! `BREP_WITH_VOIDS`, each with a sense of its own that not every writer sets alike. The inside of a
//! hollow is open space, so its faces look into it: the volume that the shell goes round counts
//! against that of the outer shell.
//! Provenance: our own code; the entity names are those of ISO 10303-42.

use crate::surfaces::{entity_table, refs};
use machinability::brep::Brep;
use machinability::geom::{cross, dot, scale};
use std::ops::Range;

/// The numbers of the shells that are hollows, each with the number of its outer shell.
fn hollows(text: &str) -> Vec<(u64, u64)> {
    let all = entity_table(text);
    let find = |id: &str| all.iter().find(|(i, _, _)| *i == id);
    let shell = |id: &str| {
        let (i, kind, args) = find(id)?;
        let own = if *kind == "ORIENTED_CLOSED_SHELL" {
            *refs(args).first()?
        } else {
            i
        };
        own.parse::<u64>().ok()
    };
    let solids = all.iter().filter(|(_, k, _)| *k == "BREP_WITH_VOIDS");
    let of = |args: &str| -> Option<Vec<(u64, u64)>> {
        let shells: Vec<u64> = refs(args).into_iter().filter_map(shell).collect();
        let (outer, inner) = shells.split_first()?;
        Some(inner.iter().map(|i| (*i, *outer)).collect())
    };
    solids.filter_map(|(_, _, a)| of(a)).flatten().collect()
}

/// The volume that the faces go round, below 0 when they look inward.
fn volume(b: &Brep, faces: &Range<usize>) -> f64 {
    let faces = b.faces.get(faces.clone()).unwrap_or_default();
    let all = faces.iter().flat_map(|f| {
        let at = |i: usize| f.vertices.get(i).copied();
        f.triangles.iter().filter_map(move |t| {
            let (x, y, z) = (at(t[0])?, at(t[1])?, at(t[2])?);
            Some(dot(x, cross(y, z)) / 6.0)
        })
    });
    all.sum()
}

/// Turns each hollow whose faces look the same way as its outer shell. `shells` are the numbers of
/// the shells that were read, each with its faces.
pub fn turn(b: &mut Brep, shells: &[(u64, Range<usize>)], text: &str) {
    let faces = |id: u64| shells.iter().find(|(i, _)| *i == id).map(|(_, f)| f);
    for (inner, outer) in hollows(text) {
        let (Some(inner), Some(outer)) = (faces(inner), faces(outer)) else {
            continue;
        };
        if volume(b, inner) * volume(b, outer) <= 0.0 {
            continue;
        }
        for f in b.faces.iter_mut().filter(|f| inner.contains(&f.id)) {
            f.triangles.iter_mut().for_each(|t| t.swap(1, 2));
            f.normal = scale(f.normal, -1.0);
            f.concave = f.concave.map(|c| !c);
        }
        let own = |e: &machinability::brep::Edge| e.faces.iter().any(|f| inner.contains(f));
        let normals = b.edges.iter_mut().filter(|e| own(e));
        for n in normals.filter_map(|e| e.normals.as_mut()) {
            *n = n.map(|x| scale(x, -1.0));
        }
    }
}
