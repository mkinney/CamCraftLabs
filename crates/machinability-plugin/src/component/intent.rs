//! The design's machining intent in SolidCraft's design storage (CamCraftLabs#395): the
//! `set-intent` and `intent` entries for agents and scripts, and the settings of a rating or a
//! fix, with the design's intent over the plugin's settings. `set-intent` writes with
//! `storage.set` only when the intent changes (one undo step); `intent` only reads. The fields,
//! checks and replies are intent.rs, tested natively. `intent-edit` (#396) opens the
//! `set-intent` dialog filled with the design's intent.
//! Provenance: our own code against SolidCraft's design storage (`docs/plugins.md`, "Design
//! storage (`storage@0.1`)", Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{forms, log};
use super::requirement::document;
use super::{invalid, run};
use crate::intent::{self, Intent};
use serde_json::{Value, json};

/// The settings of a rating: the plugin's settings `values` with the design's intent on top and
/// its confirmed threads, the reply's `intent`, and the design's intent itself (for the panel's
/// row).
pub(super) fn settings(
    values: &Value,
) -> Result<(machinability::Settings, Value, Option<Intent>), PluginError> {
    let doc = document()?;
    let design = intent::stored(&doc).map_err(|e| invalid(intent::KEY, e))?;
    let (mut s, used) =
        intent::settings(values, design.as_ref()).map_err(|e| invalid("params", e))?;
    // The tap drill matches the design keeps as confirmed (CamCraftLabs#616).
    s.tapped = crate::tapped::stored(&doc).map_err(|e| invalid(crate::tapped::KEY, e))?;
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
        // The panel's rating used the old intent (#396). Best effort: the intent is stored.
        let told = super::status(crate::text::t("status.intent_changed"))
            .and_then(|()| super::top(&crate::steps::unchecked()));
        if let Err(e) = told {
            let why = format!("machinability: could not mark the panel's rating ({e:?})");
            super::say(log::Level::Warn, &why);
        }
    }
    Ok(intent::set_reply(now.as_ref(), changed))
}

/// `intent`: the design's intent, read only.
pub(super) fn get() -> Result<Value, PluginError> {
    Ok(intent::read_reply(&document()?))
}

/// `intent-edit` (**Edit intent** in the panel, **Intent** in the ribbon, CamCraftLabs#396):
/// opens the `set-intent` dialog filled with the design's intent, or with the plugin settings
/// when the design keeps none.
pub(super) fn edit() -> Result<Value, PluginError> {
    let saved = super::stored("settings")?.unwrap_or_else(|| json!({}));
    let values = intent::edit_values(&document()?, &saved);
    forms::open(intent::SET_ENTRY, &values.to_string())?;
    Ok(json!({"opened": intent::SET_ENTRY}))
}
