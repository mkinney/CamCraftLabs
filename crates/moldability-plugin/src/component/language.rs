//! The language the user chose in the Settings (CamCraftLabs#1504): its tag on a key of its own,
//! so that the `design.changed` listener reads it on its fixed fuel, and the run that saves the
//! settings keeps the two in step. Provenance: our own code.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::user_storage;
use crate::options;
use serde_json::Value;

/// The language the Settings chose: the tag as one small JSON string on its own key, so that
/// the listener reads it on its fixed fuel; "en" when there is none or it is not
/// one the Settings offer. SolidCraft's user storage keeps JSON values only, so the tag is saved
/// as a JSON string and read back as one.
pub fn chosen() -> String {
    let tag = user_storage::get(options::LANGUAGE_KEY)
        .ok()
        .flatten()
        .and_then(|t| serde_json::from_str::<String>(&t).ok())
        .unwrap_or_default();
    if options::known_language(&tag) {
        tag
    } else {
        "en".to_string()
    }
}

/// Keeps the chosen language on its own cheap key beside the settings, wherever the settings are
/// saved (CamCraftLabs#1504).
pub fn remember(values: &Value) -> Result<(), PluginError> {
    let tag = values
        .get("language")
        .and_then(Value::as_str)
        .unwrap_or("en");
    let tag = if options::known_language(tag) {
        tag
    } else {
        "en"
    };
    let stored = serde_json::to_string(tag).map_err(|e| super::invalid("language", e))?;
    user_storage::set(options::LANGUAGE_KEY, &stored)
}
