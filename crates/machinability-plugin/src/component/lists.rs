//! The second `design.changed` listener, the step into the workspace on another design than the rated one,
//! and what a drawing keeps for both (CamCraftLabs#1515). The rules are ../lists.rs, tested natively.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.76.0.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{ui_v2 as ui, user_storage};
use super::{changed as first, intent, shape, stored, to_wit, token};
use crate::listen::{self, Listen};
use crate::options::{self, PANEL};
use crate::report::Cell;
use crate::{lists, on, rated, unrated};
use plugin_panel::kept_rows;
use serde_json::{Value, json};

/// Keeps the tables of the drawn `cells`; gives the cells with the rows that a page can add. Tables
/// that are too long or have no room in the user storage are not kept, and stay as they are.
pub(super) fn keep(cells: &[(String, Cell)]) -> Result<Vec<(String, Cell)>, PluginError> {
    let kept = lists::keep(cells, stored(unrated::SAID)?.as_ref());
    let set = |key, text: &str| user_storage::set(key, text);
    let done = kept.lists.is_some_and(|[rows, counts]| {
        set(lists::KEY, &rows).is_ok() && set(lists::COUNTS, &counts).is_ok()
    });
    if !done {
        user_storage::remove(lists::KEY)?;
        user_storage::remove(lists::COUNTS)?;
    }
    Ok(kept.cells)
}

/// Draws `cells` over the panel's rows. They are not given back one by one: SolidCraft drops the plugin's
/// memory when the run ends, and a listener has little fuel (CamCraftLabs#1512).
fn draw_over(cells: Vec<(String, Cell)>) -> Result<(), PluginError> {
    let cells = std::mem::ManuallyDrop::new(to_wit(cells));
    ui::set_data(PANEL, &cells)
}

/// Draws the page of the design `now` names over the panel of the rated one, which is not cleared: its rows
/// keep their ids for the way back. `false` when no tables are kept, as by a version before.
pub(super) fn enter(now: &Value) -> Result<bool, PluginError> {
    let Some(counts) = user_storage::get(lists::COUNTS)? else {
        return Ok(false);
    };
    let said = stored(unrated::SAID)?;
    let (on, say) = (user_storage::get(on::KEY)?, user_storage::get(listen::SAY)?);
    let drawn = (on.as_deref(), say.as_deref(), Some(counts.as_str()));
    let cells = lists::entered(now, said.as_ref(), shape, drawn);
    draw_over(cells)?;
    Ok(true)
}

/// Whether the kept tables are short enough for a run that is not the second listener's
/// (CamCraftLabs#1597), as the step into the workspace is: then the page of another design does not
/// wait for the second listener.
pub(super) fn short_counts() -> Result<bool, PluginError> {
    Ok(user_storage::get(lists::COUNTS)?.is_some_and(|c| kept_rows::few(&c)))
}

/// Draws the tables for the design `now` names, and gives whether there was something to draw. The
/// step into the workspace (`entered`) has fuel for a short list of the rating alone. It writes no storage, so
/// a listener may call it.
pub(super) fn draw(state: &Listen, now: &Value, entered: bool) -> Result<bool, PluginError> {
    // A version before kept none: its tables stay as they are.
    let Some(counts) = user_storage::get(lists::COUNTS)? else {
        return Ok(false);
    };
    // The texts are long, so they are read for the way back alone.
    let own = state.shown.is_some() && state.shown == rated::design_id(now);
    if own && entered && !kept_rows::few(&counts) {
        return Ok(false);
    }
    let rows = if own {
        user_storage::get(lists::KEY)?
    } else {
        None
    };
    let (said, on) = (stored(unrated::SAID)?, user_storage::get(on::KEY)?);
    let drawn = (on.as_deref(), rows.as_deref(), Some(counts.as_str()));
    let cells = lists::heard(state, now, said.as_ref(), drawn);
    let any = !cells.is_empty();
    if any {
        draw_over(cells)?;
    }
    Ok(any)
}

/// The entry `intent`: the user's own call, and two runs that SolidCraft starts, for the plugin has no room
/// for an entry more (manifest/entries.rs). The way out of the workspace names it, and a change its design.
pub(super) fn intent(params: &Value) -> Result<Value, PluginError> {
    if params.get("workspace").is_some() {
        first::leave()
    } else if params.get("design").is_some() {
        changed(params)
    } else {
        intent::get()
    }
}

/// The second `design.changed` listener: SolidCraft gives each one its own fuel. `changed` logs a record
/// that does not read.
fn changed(params: &Value) -> Result<Value, PluginError> {
    let now = match options::event_design(params) {
        Some(d) => d,
        None => token()?,
    };
    let text = user_storage::get(listen::KEY)?;
    let state = listen::read(text.as_deref()).unwrap_or_default();
    Ok(json!({"lists": draw(&state, &now, false)?}))
}
