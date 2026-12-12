//! The design's machining intent in SolidCraft's design storage (CamCraftLabs#396): read with
//! `storage.get` for every rating and fix, written with `storage.set` by the `intent` entry only
//! when it changes (one undo step with the rating that follows), and opened for editing by
//! **Edit intent** (`intent-edit`). The fields, the panel's sentence and the reply are intent.rs,
//! tested natively.
//! Provenance: our own code against SolidCraft's design storage (`docs/plugins.md`, "Design
//! storage (`storage@0.1`)", Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{forms, log, ui};
use super::{invalid, run, say, status, stored};
use crate::intent::{self, Source};
use crate::options::PANEL;
use machinability::Settings;
use serde_json::{Value, json};

/// The settings of a rating or a fix: `values` (the saved settings, with a call's own fields on
/// top) read as settings, with the design's intent over them, and where they came from.
pub(super) fn settings(values: &Value) -> Result<(Settings, Source), PluginError> {
    let s = crate::options::settings(values).map_err(|e| invalid("params", e))?;
    let source = intent::source(&super::requirement::document()?);
    if let Source::Unreadable(why) = &source {
        say(
            log::Level::Warn,
            &format!("machinability: the design's intent does not read ({why})"),
        );
    }
    Ok((intent::apply(&source, s), source))
}

/// `intent-edit`: opens the `intent` dialog filled with the design's intent, or with the plugin
/// settings when the design keeps none.
pub(super) fn edit() -> Result<Value, PluginError> {
    let source = intent::source(&super::requirement::document()?);
    let saved = stored("settings")?.unwrap_or_else(|| json!({}));
    let values = intent::dialog(&source, &saved);
    forms::open(intent::ENTRY, &values.to_string())?;
    Ok(json!({"opened": intent::ENTRY}))
}

/// `intent`: keeps the call's intent in the design (or removes it with `unset`), then rates the
/// design with it, as **Rate again** does. The write and the rating are one undo step. A design
/// that cannot be rated (no body) still keeps the intent: the panel and the reply say why it was
/// not rated.
pub(super) fn set(params: &Value) -> Result<Value, PluginError> {
    let want = intent::change(params).map_err(|e| invalid(intent::KEY, e))?;
    let doc = super::requirement::document()?;
    if let Some(doc) = intent::apply_change(&doc, want.as_ref()) {
        run("storage.set", &json!({ "document": doc }))?;
    }
    let kept = match &want {
        Some(i) => intent::reply(&Source::Design(i.clone())),
        None => intent::reply(&Source::Settings),
    };
    match super::rate(&json!({"panel": PANEL, "event": intent::ENTRY})) {
        Ok(reply) => Ok(reply),
        Err(PluginError::Cancelled) => Err(PluginError::Cancelled),
        Err(e) => {
            let plain = crate::failure::plain(&super::to_failure(&e));
            status(&format!(
                "Intent kept in the design. Not rated: {}",
                plain.problem
            ))?;
            ui::show_panel(PANEL, true)?;
            Ok(
                json!({"intent": kept, "rated": false, "error": plain.problem,
                      "what_to_do": plain.todo}),
            )
        }
    }
}
