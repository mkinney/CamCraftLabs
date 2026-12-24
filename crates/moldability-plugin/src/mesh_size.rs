//! How fine a mesh to ask of a body (`model.mesh`) so that it stays under the 16,384 triangles
//! that SolidCraft gives a plugin: over them the command is refused, and before SolidCraft 0.71 a
//! refused command ends the run, the caller's too. So the triangles are estimated from the faces
//! first, and a body that would have too many is refused with a normal reply.
//! Provenance: our own estimate, fitted to the meshes SolidCraft 0.68.0 gives of 33 parts.

use crate::text::{t, tf};
use machinability::geom::{len, sub};
use serde_json::Value;

/// The most triangles a body may have by the estimate: well under SolidCraft's 16,384, because the
/// estimate can be too low.
const MOST: f64 = 12_000.0;
/// The most faces of a body: more would take too many triangles of any size.
pub const MAX_FACES: usize = 1500;
/// Triangles counted on top of the faces' own: the tip of a cone takes this many.
const BASE: f64 = 2000.0;
/// How much coarser than the STEP reader's chord a mesh may be, tried in this order.
const COARSER: [f64; 4] = [1.0, 2.0, 4.0, 8.0];

/// About how many triangles a face takes with this chord.
fn triangles(face: &Value, chord: f64) -> f64 {
    let area = face["area"].as_f64().unwrap_or(0.0);
    let num = |v: &Value| v.as_f64().unwrap_or(0.0);
    let round = |r: f64| area / (3.0 * r.max(0.05) * chord);
    match face["surface_type"].as_str() {
        Some("plane") => 6.0,
        // Rolled up in one direction: long triangles, however long the face is.
        Some("cylinder") => round(num(&face["cylinder"]["radius"])).min(2000.0),
        Some("cone") => {
            let apex = crate::direct::v3(&face["cone"]["apex"]);
            let off = apex.zip(crate::direct::v3(&face["point"]));
            let half = num(&face["cone"]["half_angle_deg"]).to_radians();
            round(off.map_or(0.0, |(a, p)| len(sub(p, a)) * half.sin())).min(2000.0)
        }
        Some("sphere") => 600.0 + 3.0 * round(num(&face["sphere"]["radius"])),
        Some("torus") => 40.0 + round(num(&face["torus"]["minor"])),
        // Freeform: as if it were bent to a quarter of its size.
        _ => 40.0 + round(area.sqrt() / 4.0),
    }
}

/// True when the `model.faces` reply is of a mesh body: one face without a surface.
fn is_mesh(faces: &[Value]) -> bool {
    matches!(faces, [one] if one["surface_type"] == "other" && one["exact"] == false)
}

/// The chord to ask the mesh of a body with, in mm, from its `model.faces` reply; or why the body
/// is not checked.
pub fn chord(reply: &Value) -> Result<f64, String> {
    let faces = reply["faces"].as_array().ok_or(t("error.direct.mesh"))?;
    if is_mesh(faces) {
        return Err(t("error.direct.is_mesh").into());
    }
    let fits = |c: &f64| BASE + faces.iter().map(|f| triangles(f, *c)).sum::<f64>() <= MOST;
    COARSER
        .iter()
        .map(|k| k * machinability_web::step::DEFLECTION)
        .find(fits)
        .filter(|_| faces.len() <= MAX_FACES)
        .ok_or_else(|| tf("error.direct.faces", &[("count", &faces.len())]))
}
