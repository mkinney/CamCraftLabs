//! Whether a corner can have a relief at all, before one is planned (CamCraftLabs#1332): the advice
//! puts the relief first only where one has room, and a seal face that the part does not have is
//! refused, so that a typing error does not leave a face without its protection.
//! Provenance: our own code.

use super::{Options, Shape, one};
use crate::brep::Brep;
use crate::fix;
use crate::geom::Mesh;
use crate::settings::Settings;
use crate::text::tr;

/// True when the corner edge `index` of `brep`, on a body with the mesh `mesh`, has room for a
/// relief as it is offered: either shape, with the default wall and radius. `s` are the settings
/// inside a rating, which have the limits of the material already: they must not count twice.
pub fn has_room(brep: &Brep, mesh: &Mesh, index: usize, s: &Settings) -> bool {
    let Some(e) = brep.edges.get(index) else {
        return false;
    };
    let Ok(target) = fix::corner(brep, 0, e.mid, &e.faces) else {
        return false;
    };
    [Shape::Diagonal, Shape::Side]
        .iter()
        .any(|shape| one(brep, mesh, e, &target, &Options::new(*shape), s).is_ok())
}

/// Refuses a face number of `seal_faces` that the part does not have.
pub(super) fn known_seals(brep: &Brep, s: &Settings) -> Result<(), String> {
    match s.seal_faces.iter().find(|f| **f >= brep.faces.len()) {
        Some(face) => Err(tr!("fix.relief.no_face", face = face)),
        None => Ok(()),
    }
}
