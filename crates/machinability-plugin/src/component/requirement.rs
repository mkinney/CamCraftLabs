//! The design's pass/fail requirement in SolidCraft's design storage (CamCraftLabs#398): read
//! with `storage.get` (the plugin's own document of the open design) and written with
//! `storage.set` only when it changes, so a rating that keeps it adds no undo step. The syntax,
//! the verdict and the panel rows are requirement.rs, tested natively.
//! Provenance: our own code against SolidCraft's design storage (`docs/plugins.md`, "Design
//! storage (`storage@0.1`)", Apache-2.0), v0.60.2.

use super::craft::plugin::forms;
use super::craft::plugin::types::PluginError;
use super::{invalid, run, stored};
use crate::requirement;
use serde_json::{Value, json};

/// The plugin's document in the open design (`null` when it keeps none): the requirement and
/// the machining intent (intent.rs, #395).
pub(super) fn document() -> Result<Value, PluginError> {
    let data = run("storage.get", &json!({}))?;
    Ok(data.get("document").cloned().unwrap_or(Value::Null))
}

/// The requirement a rating is judged by: the one the call's `requirement` field gives, stored
/// in the design when it differs, or else the design's own. A line that does not read is refused
/// before anything is rated or stored.
pub(super) fn for_rating(params: &Value) -> Result<Option<String>, PluginError> {
    let change = requirement::change(params).map_err(|e| invalid(requirement::KEY, e))?;
    let doc = document()?;
    let (text, write) = requirement::apply_change(&doc, &change);
    if let Some(doc) = write {
        run("storage.set", &json!({ "document": doc }))?;
    }
    Ok(text)
}

/// The design's requirement as it is stored, for a fix's new rating.
pub(super) fn current() -> Result<Option<String>, PluginError> {
    Ok(requirement::stored(&document()?))
}

/// Opens **Settings** with the saved settings, and with the design's requirement in its field so the
/// user sees and edits the line the design keeps.
pub(super) fn settings() -> Result<Value, PluginError> {
    let mut values = stored("settings")?.unwrap_or_else(|| json!({}));
    if let (Some(text), Some(o)) = (current()?, values.as_object_mut()) {
        o.insert(requirement::KEY.into(), json!(text));
    }
    forms::open("rate", &values.to_string())?;
    Ok(json!({"opened": "rate"}))
}
