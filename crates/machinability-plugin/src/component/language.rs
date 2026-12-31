//! The languages in the user storage (CamCraftLabs#1504): the one that the Settings chose and the one
//! of the panel on the screen, each as one small JSON string on a key of its own, so that the
//! `design.changed` listener reads it on its fixed fuel. The rules are ../language.rs, tested
//! natively. Provenance: our own code.

use super::craft::plugin::types::PluginError;
use super::quiet::user_storage;
use super::{Value, stored, token};
use crate::language::{self, DRAWN, KEY};

/// The tag on the key `key`. `with_language` takes one that it does not know as English.
fn tag(key: &str) -> Option<String> {
    let text = user_storage::get(key).ok().flatten()?;
    Some(text.trim_matches('"').to_string())
}

fn set(key: &str, tag: &str) -> Result<(), PluginError> {
    user_storage::set(key, &format!("\"{tag}\""))
}

/// The language that the Settings chose.
fn chosen() -> String {
    tag(KEY).unwrap_or_else(language::english)
}

/// The language of the run `entry`.
pub fn of_run(entry: &str, params: &str) -> String {
    language::of_run(entry, params, chosen, || panel(entry))
}

/// The language of the panel that the run `entry` works on. Each design keeps its own panel, and a
/// click draws that of the open design; the listener and the way out of the workspace leave the one on
/// the screen, and read only its key.
fn panel(entry: &str) -> Option<String> {
    if matches!(entry, "changed" | "intent") {
        return tag(DRAWN);
    }
    let ratings = stored("ratings").ok().flatten();
    let now = token().ok();
    let kept = now.and_then(|now| crate::rated::language(ratings.as_ref(), &now));
    kept.or_else(|| tag(DRAWN))
}

/// Notes that the panel is drawn from its first row in the language of this run.
pub fn note_drawn() -> Result<(), PluginError> {
    set(DRAWN, crate::text::language())
}

/// Saves the language of the settings `values` beside them. A run that fails after it saves neither:
/// SolidCraft drops what a failed call wrote.
pub fn remember(values: &Value) -> Result<(), PluginError> {
    let Some(new) = language::language_of(values) else {
        return Ok(());
    };
    set(KEY, new)
}
