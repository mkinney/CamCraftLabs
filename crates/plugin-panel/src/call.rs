//! Whose call is it? (CamCraftLabs#1631, #1632). SolidCraft runs the same entry for the user's dialog and
//! for a program (a script, an agent), and does not say which. The dialog sends every field that has a
//! value, also those that the user left alone; a program sends the few that it needs. What the user
//! runs draws the panel and is kept for the next click; a program has its answer in the reply, so its call
//! keeps nothing: no settings, no panel, no file, and nothing that stops another run.
//! Provenance: our own code against SolidCraft's plugin dialog (Apache-2.0), v0.77.0.

use serde_json::Value;

/// Whether `params` are those of a dialog that always sends `fields`.
pub fn is_dialog(params: &Value, fields: &[&str]) -> bool {
    fields
        .iter()
        .all(|f| params.get(f).is_some_and(|v| !v.is_null()))
}

/// The fields of `schema` that its dialog always sends: a switch, a number with a default, a text with
/// one, and a choice whose list has the empty text. A field that shows only at times is not in it.
pub fn always_sent(schema: &Value) -> Vec<&str> {
    let fields = schema.get("properties").and_then(Value::as_object);
    fields
        .into_iter()
        .flatten()
        .filter(|(_, f)| f.get("x-solidcraft-visible-when").is_none() && has_value(f))
        .map(|(name, _)| name.as_str())
        .collect()
}

fn has_value(field: &Value) -> bool {
    match field.get("default") {
        Some(Value::String(s)) if s.is_empty() => lists_empty(field),
        Some(Value::Null) | None => field.get("type").and_then(Value::as_str) == Some("boolean"),
        Some(_) => true,
    }
}

fn lists_empty(field: &Value) -> bool {
    let list = |key: &str| field.get(key).and_then(Value::as_array);
    let is_empty = |v: Option<&Value>| v.and_then(Value::as_str) == Some("");
    list("enum").is_some_and(|l| l.iter().any(|v| is_empty(Some(v))))
        || list("oneOf").is_some_and(|l| l.iter().any(|c| is_empty(c.get("const"))))
}

/// Defines `mod quiet`: the plugin's writes to its user storage and to its panel, which do nothing in
/// the call of a program. Expand it beside the module `craft` of the WIT, and use
/// `quiet::user_storage` and `quiet::ui` in place of the plain ones, so that no write is forgotten.
#[macro_export]
macro_rules! wit_quiet {
    () => {
        /// The writes that the call of a program leaves out (plugin_panel::call).
        mod quiet {
            use super::craft::plugin::types::{Datum, PluginError};
            use std::sync::atomic::{AtomicBool, Ordering};

            static ON: AtomicBool = AtomicBool::new(false);

            /// Whether this run is the call of a program.
            pub(super) fn on() -> bool {
                ON.load(Ordering::Relaxed)
            }

            pub(super) fn set(quiet: bool) {
                ON.store(quiet, Ordering::Relaxed);
            }

            /// Does `write`, but not in the call of a program.
            fn unless_on(
                write: impl FnOnce() -> Result<(), PluginError>,
            ) -> Result<(), PluginError> {
                if on() { Ok(()) } else { write() }
            }

            pub mod user_storage {
                use super::super::craft::plugin::user_storage as host;
                use super::{PluginError, unless_on};
                pub use host::{get, list};

                pub fn set(key: &str, value: &str) -> Result<(), PluginError> {
                    unless_on(|| host::set(key, value))
                }

                pub fn remove(key: &str) -> Result<(), PluginError> {
                    unless_on(|| host::remove(key).map(|_| ()))
                }
            }

            pub mod ui {
                use super::super::craft::plugin::ui_v2 as host;
                use super::{Datum, PluginError, unless_on};

                pub fn set_data(panel: &str, data: &[Datum]) -> Result<(), PluginError> {
                    unless_on(|| host::set_data(panel, data))
                }

                pub fn clear_data(panel: &str) -> Result<(), PluginError> {
                    unless_on(|| host::clear_data(panel))
                }

                pub fn show_panel(panel: &str, show: bool) -> Result<(), PluginError> {
                    unless_on(|| host::show_panel(panel, show))
                }
            }
        }
    };
}
