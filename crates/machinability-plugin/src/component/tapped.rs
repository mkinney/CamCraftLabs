//! **Confirm threads** (CamCraftLabs#616): keeps the tap drill matches of the rating shown in the
//! design's storage (`storage.set`, one undo step, only when they change) and rates again, so the
//! holes are checked as threads. The last rating's proposals are kept in the plugin's user
//! storage with the design they are of. The rules are tapped.rs, tested natively.
//! Provenance: our own code against SolidCraft's design storage (`docs/plugins.md`, "Design
//! storage (`storage@0.1`)", Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{log, ui_v2 as ui, user_storage};
use super::requirement::document;
use super::{invalid, rate_run, run, status, stored, token};
use crate::options::PANEL;
use crate::tapped::{self, KEY, PROPOSED};
use crate::text::t;
use machinability::Analysis;
use serde_json::{Value, json};

/// Keeps the proposals of the rating of the design `now` names, for the next click.
pub(super) fn keep(now: &Value, a: &Analysis) -> Result<(), PluginError> {
    let id = crate::rated::design_id(now);
    let record = tapped::proposed_record(id.as_deref(), a);
    user_storage::set(PROPOSED, &record.to_string())
}

/// [`keep`] after a fix's new rating (apply.rs, apply_more.rs): best effort, as the fix has
/// changed the design by then and a failed call would take it back. A record that could not be
/// stored is logged; the next **Check part** stores it.
pub(super) fn keep_after_fix(now: &Value, a: &Analysis) {
    if let Err(e) = keep(now, a) {
        let why = format!("machinability: could not keep the fixed design's proposals ({e:?})");
        super::say(log::Level::Warn, &why);
    }
}

/// [`tapped::ENTRY`]: confirms the proposals of the rating shown (or the threads a call names),
/// or takes confirmations out, and rates the design again when the design's list changed.
pub(super) fn confirm(params: &Value) -> Result<Value, PluginError> {
    // One rule (CamCraftLabs#1597): a press that arrives while the panel's record is of another
    // design changes nothing and says "Press Check part first".
    if super::press_on_another_design(params)? {
        let line = t("step.press");
        status(line)?;
        ui::show_panel(PANEL, true)?;
        return Ok(json!({"changed": false, "status": line}));
    }
    let change = tapped::change(params).map_err(|e| invalid(KEY, e))?;
    let design = token()?;
    let id = crate::rated::design_id(&design);
    let proposed = tapped::proposed_for(stored(PROPOSED)?.as_ref(), id.as_deref());
    let (now, write) =
        tapped::apply(&document()?, &change, &proposed).map_err(|e| invalid(KEY, e))?;
    let Some(doc) = write else {
        let text = tapped::unchanged(&change, super::step::is_current(&design)?);
        status(text)?;
        ui::show_panel(PANEL, true)?;
        return Ok(json!({"changed": false, "confirmed": now, "status": text}));
    };
    run("storage.set", &json!({ "document": doc }))?;
    // The panel's rating used the old list: rate again with the saved settings.
    let (mut reply, _) = rate_run(&json!({ "panel": PANEL }), false)?;
    // Without its own words the press looks as if it did nothing (CamCraftLabs#1498).
    if let Some(text) = tapped::checked(&now) {
        status(&text)?;
        reply["status"] = json!(text);
    }
    reply["changed"] = json!(true);
    reply["confirmed"] = json!(now);
    Ok(reply)
}
