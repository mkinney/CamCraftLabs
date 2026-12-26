//! The host calls of `check-part` (check_part.rs): read-only, no file, no storage, no panel.
//! Provenance: our own code.

use super::craft::plugin::types::PluginError;
use super::{invalid, limits, parts, run, to_failure};
use crate::check_part::{chosen, wanted};
use crate::direct::Listed;
use crate::failure;
use crate::in_place::in_moved_component;
use crate::mesh_size::chord;
use crate::text::t;
use serde_json::{Value, json};

fn checked(params: &Value) -> Result<Value, PluginError> {
    let ask = wanted(params).map_err(|e| invalid("params", e))?;
    let names = chosen(&ask.bodies, parts()?).map_err(PluginError::Unsupported)?;
    let mut listed = Vec::with_capacity(names.len());
    for name in &names {
        let faces = run("model.faces", &json!({ "body": name }))?;
        let chord = chord(&faces).map_err(PluginError::Unsupported)?;
        let edges = run("model.edges", &json!({ "body": name }))?;
        let mesh = run("model.mesh", &json!({"body": name, "tolerance": chord}))?;
        listed.push((Listed { faces, edges, mesh }, chord));
    }
    let list = || run("component.list", &json!({"compact": true, "bodies": true}));
    if in_moved_component(&listed, list)? {
        return Err(PluginError::Unsupported(t("error.direct.mesh").into()));
    }
    crate::check_part::check(&ask.settings, &names, &listed, Some(limits::memory()))
        .map(|c| c.reply)
        .map_err(PluginError::Unsupported)
}

/// The reply of a check, or of one that could not be made: only a cancel stays an error.
pub fn entry(params: &Value) -> Result<Value, PluginError> {
    match checked(params) {
        Err(PluginError::Cancelled) => Err(PluginError::Cancelled),
        Err(e) => {
            // The panel's advice (press Check again) is not the caller's.
            let problem = failure::plain(&to_failure(&e)).problem;
            let todo = t("failure.part.todo");
            Ok(json!({"checked": false, "error": problem, "what_to_do": todo}))
        }
        reply => reply,
    }
}
