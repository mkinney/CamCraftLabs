//! The check of the part that is open: its bodies, the exported part, the names of its faces and the
//! rating. Split from component.rs, because the other sides (sides.rs) check it too, without a new panel.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{control, log};
use super::{bodies, memory, read, run, say};
use crate::text::t;
use serde_json::{Value, json};

/// Rates the open design with the settings `s`; draws and keeps nothing.
pub(super) fn part(s: &machinability::Settings) -> Result<crate::Rated, PluginError> {
    control::progress(0.05, t("progress.reading"));
    // The jaws and other fixtures (CamCraftLabs#1085) are not the part.
    let all = bodies()?;
    let bodies = machinability::jaws::parts(&all);
    if bodies.is_empty() {
        return Err(PluginError::Unsupported(t("error.no_body").into()));
    }
    control::progress(0.1, t("progress.exporting"));
    let part = read::part(crate::STEP_FILE, &all, &bodies)?.map_err(PluginError::Unsupported)?;
    control::progress(0.2, t("progress.naming"));
    // Naming is best effort: a body SolidCraft cannot list keeps `face <n>`; the log says why.
    let model_faces: Vec<Value> = bodies
        .iter()
        .take(crate::MAX_NAMED_BODIES)
        .map(|b| {
            run("model.faces", &json!({ "body": b })).unwrap_or_else(|e| {
                let why = format!("machinability: model.faces of {b} failed ({e:?}); its faces are numbered, not named");
                say(log::Level::Warn, &why);
                Value::Null
            })
        })
        .collect();
    control::progress(0.3, t("progress.checking"));
    crate::rate_part(part, s, &bodies, &model_faces, Some(memory()))
        .map_err(PluginError::Unsupported)
}
