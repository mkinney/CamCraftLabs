//! The design's machining intent in SolidCraft's design storage (CamCraftLabs#395): the
//! `set-intent` and `intent` entries for agents and scripts, and the settings of a rating or a
//! fix, with the design's intent over the plugin's settings. `set-intent` writes with
//! `storage.set` only when the intent changes (one undo step); `intent` only reads. The fields,
//! checks and replies are intent.rs, tested natively.
//! Provenance: our own code against SolidCraft's design storage (`docs/plugins.md`, "Design
//! storage (`storage@0.1`)", Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::requirement::document;
use super::{invalid, run};
use crate::intent::{self, Intent};
use serde_json::{Value, json};

/// The settings of a rating: the plugin's settings `values` with the design's intent on top, the
/// reply's `intent`, and the design's intent itself (for the panel's row).
pub(super) fn settings(
    values: &Value,
) -> Result<(machinability::Settings, Value, Option<Intent>), PluginError> {
    let design = intent::stored(&document()?).map_err(|e| invalid(intent::KEY, e))?;
    let (s, used) = intent::settings(values, design.as_ref()).map_err(|e| invalid("params", e))?;
    Ok((s, used, design))
}

/// `set-intent`: checks every field, then stores the new intent when it differs.
pub(super) fn set(params: &Value) -> Result<Value, PluginError> {
    let change = intent::change(params).map_err(|e| invalid(intent::KEY, e))?;
    let (now, write) =
        intent::apply_change(&document()?, &change).map_err(|e| invalid(intent::KEY, e))?;
    let changed = write.is_some();
    if let Some(doc) = write {
        run("storage.set", &json!({ "document": doc }))?;
    }
    Ok(intent::set_reply(now.as_ref(), changed))
}

/// `intent`: the design's intent, read only.
pub(super) fn get() -> Result<Value, PluginError> {
    Ok(intent::read_reply(&document()?))
}
