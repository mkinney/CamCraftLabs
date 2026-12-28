//! What the panel says of a run that failed (CamCraftLabs#315). Split from component.rs to keep each
//! file short.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{log, ui_v2 as ui, user_storage};
use super::{say, shown, status, store_rating, to_wit, token};
use crate::failure::{self, Failure};
use crate::options::PANEL;
use serde_json::{Value, json};

pub(super) fn to_failure(e: &PluginError) -> Failure {
    match e {
        PluginError::PermissionDenied(r) => Failure::PermissionDenied(r.clone()),
        PluginError::CommandFailed(c) => Failure::CommandFailed {
            command: c.command.clone(),
            reason: c.reason.clone(),
        },
        PluginError::LimitExceeded(r) => Failure::LimitExceeded(r.clone()),
        PluginError::InvalidManifest(f) | PluginError::InvalidInput(f) => Failure::InvalidInput {
            field: f.field.clone(),
            reason: f.reason.clone(),
        },
        PluginError::Trap(r) => Failure::Trap(r.clone()),
        PluginError::Cancelled => Failure::Cancelled,
        PluginError::Unsupported(r) => Failure::Unsupported(r.clone()),
    }
}

/// A run started in the panel that failed with the design unchanged (CamCraftLabs#315): the
/// panel says what went wrong and what to do, and the call ends without error, because
/// SolidCraft drops the panel updates of a call that fails. A failed rating leaves no rows of
/// the old one; a failed fix leaves the rating, which still holds, with the reason as status.
/// **Make it** rates first (CamCraftLabs#1295), so its failure before the page is a rating's
/// (CamCraftLabs#1515): the panel says why, instead of SolidCraft's "did not run" box.
pub(super) fn tell_panel(entry: &str, e: &PluginError) -> Result<Value, PluginError> {
    let plain = failure::plain(&to_failure(e));
    // Not a warning: SolidCraft would put it beside its own "finished" in one message.
    say(
        log::Level::Info,
        &format!(
            "machinability: {entry} failed: {} {}",
            plain.problem, plain.todo
        ),
    );
    let key = if entry == "rate" || entry == crate::make_it::ENTRY {
        ui::clear_data(PANEL)?;
        ui::set_data(PANEL, &to_wit(failure::rate_cells(&plain)))?;
        // The listener must not mark the empty panel as an out-of-date rating.
        let now = token()?;
        store_rating(&now, Value::Null)?;
        let why = crate::listen::failed(&now, &plain);
        user_storage::set(crate::listen::SAID, &why.to_string())?;
        shown(&now)?;
        "rated"
    } else {
        // The words of the status: a fix that did not run, or jaws not drawn (#1273).
        let line = if entry == crate::jaws::ENTRY {
            failure::jaws_status(&plain)
        } else {
            failure::fix_status(&plain)
        };
        status(&line)?;
        "applied"
    };
    ui::show_panel(PANEL, true)?;
    Ok(json!({key: false, "error": plain.problem, "what_to_do": plain.todo}))
}
