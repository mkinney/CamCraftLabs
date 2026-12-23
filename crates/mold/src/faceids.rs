//! The place of each face id in `Brep::faces` (CamCraftLabs#1059). The triangles of a `Mesh`
//! carry the face id (`machinability::geom::Tri::face`), while `Brep::faces` is kept in the order
//! of the file, and a file may list its faces in any order; a rule that holds both the ids of the
//! samples and the faces of the part maps one to the other instead of taking the two for one.
//! Provenance: our own code; no outside source.

use machinability::brep::{Brep, Face};
use std::collections::BTreeMap;

/// The place in `brep.faces` of every face id the file holds.
pub(crate) fn places(brep: &Brep) -> BTreeMap<usize, usize> {
    brep.faces
        .iter()
        .enumerate()
        .map(|(place, f)| (f.id, place))
        .collect()
}

/// The face of id `id`, when the file holds that id.
pub(crate) fn face<'a>(
    brep: &'a Brep,
    places: &BTreeMap<usize, usize>,
    id: usize,
) -> Option<&'a Face> {
    places.get(&id).and_then(|&place| brep.faces.get(place))
}
