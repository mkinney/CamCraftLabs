//! The `design.changed` listener's run (CamCraftLabs#309, #384). Split from component.rs to keep
//! each file short. Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::log;
use super::craft::plugin::types::PluginError;
use super::quiet::{ui, user_storage};
use super::{data, lists, say, shape, stored, token};
use crate::lists::LISTENER_CELLS;
use crate::on;
use crate::options::{self, PANEL};
use crate::report::Cell;
use crate::text::t;
use serde_json::Value;

/// Draws the panel of a design without a rating. SolidCraft lets the listener write cells but not clear
/// the panel, so only the user's own step into the workspace (`entered`) clears it. The listener comes
/// here only for a panel that is empty or shows these cells already. The step into the workspace draws
/// the newest rows of the saved log too, so a restart does not empty the Log tab (CamCraftLabs#1505);
/// the listener leaves that tab as it is, and does not pay for the log from its fuel. What an earlier rating
/// left in the panel of the design `now` names goes too (CamCraftLabs#1597).
fn draw(now: &Value, entered: bool, mut cells: Vec<(String, Cell)>) -> Result<(), PluginError> {
    if entered {
        ui::clear_data(PANEL)?;
    }
    if entered {
        let log = user_storage::get(crate::runlog::NEWEST)?;
        cells.extend(crate::runlog::newest_rows(log.as_deref()));
    } else {
        lists::only(now, &mut cells, LISTENER_CELLS)?;
    }
    lists::draw_over(cells)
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
    let checked = crate::listen::check(&state, &now, shape);
    let (reply, mut shown) = crate::listen::shown(&state, checked, data);
    // A design without a rating (CamCraftLabs#1498): the panel says what to do first in each tab. It
    // keeps the panel of another design until the user opens the workspace.
    let entered = params.get("workspace").is_some();
    if entered {
        // Only here: the listener may not show a panel that the user closed.
        ui::show_panel(PANEL, true)?;
    }
    match reply.get("state") {
        // Over the panel of the rated design, which must come back whole (CamCraftLabs#1515).
        Some(s)
            if entered
                && s == "other_design"
                && state.current.is_some()
                && lists::enter(&now, LISTENER_CELLS)? =>
        {
            return Ok(reply);
        }
        Some(state) if entered || state == "not_rated" => {
            let said = stored(crate::unrated::SAID)?;
            let none = t("status.not_rated_yet");
            let cells = crate::unrated::unrated(said.as_ref(), &now, shape, none);
            draw(&now, entered, cells)?;
            return Ok(reply);
        }
        None if entered && reply["rated"] != true => {
            draw(&now, entered, crate::report::first(t("panel.first")))?;
            return Ok(reply);
        }
        _ => {}
    }
    // What a press said here, as that the log is saved (CamCraftLabs#1602).
    if reply["state"] == "other_design"
        && let Some(shown) = shown.as_mut()
        && let Some(line) = crate::unrated::line_of(stored(crate::unrated::SAID)?.as_ref(), &now)
    {
        shown.status = line.into();
    }
    let record = user_storage::get(on::KEY)?;
    let said = user_storage::get(crate::listen::SAY)?;
    let mut cells = crate::listen::over(&reply, shown.as_ref(), record.as_deref(), said.as_deref());
    let step = user_storage::get(crate::listen::STEP)?;
    cells.extend(crate::listen::step_over(&reply, step.as_deref()));
    if crate::listen::design(&reply) == Some(on::Design::Other) {
        lists::only(&now, &mut cells, LISTENER_CELLS)?;
    }
    if !cells.is_empty() {
        lists::draw_over(cells)?;
    }
    if entered {
        // The other listener does it for an open workspace (component/lists.rs).
        lists::draw(&state, &now, true)?;
    }
    Ok(reply)
}
