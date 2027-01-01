//! The check of a part for a silicone mold from SolidCraft's own lists (CamCraftLabs#961): the
//! faces, edges and mesh of each body, as `check-part` reads them (part.rs). The trapped air is
//! found on one closed mesh, and the STEP reader meshes each face alone, which leaves cracks
//! between round faces.
//! Provenance: our own code.

use super::craft::plugin::types::PluginError;
use super::{components, run};
use crate::direct::Listed;
use crate::in_place::in_moved_component;
use crate::mesh_size::chord;
use crate::text::t;
use serde_json::{Value, json};

/// Reads `bodies` and checks them with `s`. A part in a moved or turned component is refused:
/// SolidCraft gives its mesh in the component's own coordinates.
pub fn checked(
    s: &mold::Settings,
    marks: &[Value],
    (bodies, copies): (&[String], &[String]),
    memory: machinability_plugin::Memory,
) -> Result<crate::Checked, PluginError> {
    // Every body is read, so more than the lists can name is refused, as `check-part` does.
    crate::check_part::at_most(bodies.len()).map_err(PluginError::Unsupported)?;
    let mut listed = Vec::with_capacity(bodies.len());
    for name in bodies {
        let faces = run("model.faces", &json!({ "body": name }))?;
        let chord = chord(&faces).map_err(PluginError::Unsupported)?;
        let edges = run("model.edges", &json!({ "body": name }))?;
        let mesh = run("model.mesh", &json!({"body": name, "tolerance": chord}))?;
        listed.push((Listed { faces, edges, mesh }, chord));
    }
    if in_moved_component(&listed, components)? {
        return Err(PluginError::Unsupported(t("error.silicone.moved").into()));
    }
    let (brep, whole) = crate::whole::or_whole(&listed).map_err(PluginError::Unsupported)?;
    let faces: Vec<Value> = listed.iter().map(|(l, _)| l.faces.clone()).collect();
    let mut checked = crate::check_read(brep, s, marks, (bodies, copies), &faces, Some(memory))
        .map_err(PluginError::Unsupported)?;
    if whole {
        crate::whole::tell(&mut checked);
    }
    Ok(checked)
}
