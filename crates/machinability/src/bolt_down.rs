//! A part with nothing to hold it by in a later setup (CamCraftLabs#1294): a threaded hole that the
//! setup from the other side makes in its underside, and a screw through a plate. `advice` asks
//! here; the fix is in the file of MACH-HOLD.
//! Provenance: our own geometry; bolting a part down by its own thread is general shop practice. The
//! text gives no size of the thread, because it depends on the cut.

use crate::brep::Brep;
use crate::geom::{Mesh, dot};
use crate::own_piece::SCREW_ROOM;
use crate::own_piece_room as room;
use crate::plan::{Hold, Setup, all_vertices};
use crate::rules::Hit;
use crate::settings::Settings;

/// The rule of a setup with no way to hold the part.
pub const RULE: &str = "MACH-HOLD";
const ALIGN: f64 = 0.9998;

/// A setup before the one of the finding works from the opposite side and can be held, and over the
/// lowest `min_grip` of the part, where a flat for the plate is cut, there is solid material for a
/// screw, as deep as it is wide.
pub fn helps(mesh: &Mesh, brep: &Brep, s: &Settings, plan: &[Setup], h: &Hit) -> bool {
    let own = |p: &Setup| p.hold == Hold::None && p.faces == h.faces;
    let Some(i) = plan.iter().position(own) else {
        return false;
    };
    let d = plan[i].direction;
    let over = |q: &Setup| dot(q.direction, d) < -ALIGN && q.hold != Hold::None;
    if !plan[..i].iter().any(over) {
        return false;
    }
    let low = all_vertices(brep).map(|v| dot(*v, d));
    let low = low.fold(f64::MAX, f64::min);
    let wide = SCREW_ROOM * crate::hole_small::for_new_holes(s);
    room::screw(&mesh.tris, d, low + s.min_grip, wide)
}
