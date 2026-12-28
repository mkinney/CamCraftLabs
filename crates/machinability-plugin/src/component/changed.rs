//! The `design.changed` listener's run (CamCraftLabs#309, #384). Split from component.rs to keep
//! each file short. Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{log, ui_v2 as ui, user_storage};
use super::{data, fingerprint, say, stored, to_wit, token};
use crate::options::{self, PANEL};
use crate::report::Cell;
use crate::text::t;
use crate::{on, panel, steps};
use serde_json::Value;

/// Draws the panel of a design without a rating. SolidCraft lets the listener write cells but not clear
/// the panel, so only the user's own step into the workspace (`entered`) clears it. The listener comes
/// here only for a panel that is empty or shows these cells already.
fn draw(entered: bool, cells: Vec<(String, Cell)>) -> Result<(), PluginError> {
    if entered {
        ui::clear_data(PANEL)?;
    }
    ui::set_data(PANEL, &to_wit(cells))
}

/// The user leaves the plugin's workspace: the panel goes with it, so that it does not take half of the
/// column of another plugin's workspace (CamCraftLabs#1498). A press in the ribbon shows it again.
pub(super) fn leave() -> Result<Value, PluginError> {
    ui::show_panel(PANEL, false)?;
    Ok(serde_json::json!({"shown": false}))
}

/// The `design.changed` listener (and the same check from the Plugins menu, and when the user opens
/// the plugin's workspace): when the design's
/// shape is not the rated one, the panel says so; a new token with the same shape (a row click,
/// a rating, an undo and redo) does not (rated.rs). Another open design shows its own rating,
/// or says it has none (CamCraftLabs#309). A listener may not export or analyze (it is
/// read-only, with a small budget), so it does not rate again by itself; `inspect.measure` is a
/// read-only command, and so is `storage.get`, which says whether the requirement or the intent
/// changed (CamCraftLabs#1386). It reads only its own small record (listen.rs, CamCraftLabs#384): the
/// whole `ratings` would cost too much of its fixed fuel.
pub(super) fn changed(params: &Value) -> Result<Value, PluginError> {
    let now = match options::event_design(params) {
        Some(d) => d,
        None => token()?,
    };
    let text = user_storage::get(crate::listen::KEY)?;
    let state = crate::listen::read_or_log(text.as_deref(), |why| say(log::Level::Warn, why));
    let checked = crate::listen::check(&state, &now, fingerprint);
    let (mut reply, shown) = crate::listen::shown(&state, checked, data);
    // The reply names the status the panel is drawn with, so a click-through test can read what
    // the listener left on the panel: after **Show jaws** it is the line of the jaws, not the
    // resting line (CamCraftLabs#1512).
    if let Some(shown) = &shown {
        reply["status"] = shown.status.clone().into();
    }
    // A design without a rating (CamCraftLabs#1498): the panel says what to do first in each tab. It
    // keeps the panel of another design until the user opens the workspace.
    let entered = params.get("workspace").is_some();
    if entered {
        // Only here: the listener may not show a panel that the user closed.
        ui::show_panel(PANEL, true)?;
    }
    match reply.get("state") {
        Some(state) if entered || state == "not_rated" => {
            let said = stored(crate::listen::SAID)?;
            let none = t("status.not_rated_yet");
            draw(entered, crate::listen::unrated(said.as_ref(), &now, none))?;
            return Ok(reply);
        }
        None if entered && reply["rated"] != true => {
            draw(entered, crate::report::first(t("panel.first")))?;
            return Ok(reply);
        }
        _ => {}
    }
    let record = user_storage::get(on::KEY)?;
    let record = record.as_deref().map(|r| r.trim_matches('"'));
    let mut cells = Vec::new();
    if let Some(shown) = shown {
        cells = panel::status_over(&shown.status, on::status_rows(record));
        if let Some(rows) = &shown.top {
            cells.extend(steps::top_rows(rows));
        }
    }
    // The buttons that cannot work on this design go grey, and come back with the rated one.
    if let Some(design) = crate::listen::design(&reply) {
        cells.extend(on::changed(record, design));
    }
    if !cells.is_empty() {
        ui::set_data(PANEL, &to_wit(cells))?;
    }
    Ok(reply)
}
