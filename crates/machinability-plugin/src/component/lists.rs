//! The second `design.changed` listener, the step into the workspace on another design than the rated one,
//! and what a drawing keeps for both (CamCraftLabs#1515). The rules are ../lists.rs, tested natively.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.76.0.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{ui_v2 as ui, user_storage};
use super::{changed as first, intent, shape, status, step, stored, to_wit, token};
use crate::listen::{self, Listen};
use crate::lists::LISTENER_CELLS;
use crate::options::{self, PANEL};
use crate::report::{Cell, LAYOUT};
use crate::{lists, on, rated, unrated};
use plugin_panel::{kept_rows, unchecked};
use serde_json::{Value, json};

/// The rows that can stand in the panel of the design `now` names (plugin_panel::unchecked).
fn own_rows(now: &Value) -> Result<unchecked::Rows, PluginError> {
    let kept = user_storage::get(unchecked::KEY)?;
    let id = rated::design_id(now).unwrap_or_default();
    Ok(unchecked::rows(kept.as_deref(), &id, &LAYOUT))
}

/// Makes `page` all that the panel of the design `now` names shows, which has no current rating, with at most
/// `most` cells.
pub(super) fn only(
    now: &Value,
    page: &mut Vec<(String, Cell)>,
    most: usize,
) -> Result<(), PluginError> {
    unchecked::only_within(page, &LAYOUT, own_rows(now)?, most);
    Ok(())
}

/// Notes the rows of `cells`, which the panel of the open design shows from now on.
fn note(cells: &[(String, Cell)]) -> Result<(), PluginError> {
    let Some(id) = rated::design_id(&token()?) else {
        return Ok(());
    };
    let kept = user_storage::get(unchecked::KEY)?;
    let note = unchecked::note(kept.as_deref(), &id, &LAYOUT, cells, false);
    user_storage::set(unchecked::KEY, &note)
}

/// Says `line` on the design `now` names while the rating of another one is current: the page of a design
/// that was not checked, and nothing is kept.
pub(super) fn refuse(now: &Value, line: &str) -> Result<(), PluginError> {
    // A press has the fuel of its entry, not a listener's.
    enter(now, usize::MAX)?;
    let on = user_storage::get(on::KEY)?;
    let rows = on::status_rows(on.as_deref().map(|r| r.trim_matches('"')));
    let mut cells = crate::panel::status_over(line, rows);
    unchecked::under(&mut cells, own_rows(now)?);
    draw_over(cells)
}

/// Says `line`, which is not about the shape of the design, on the design `now` names, with the run log `log`.
/// While the rating of another design is current it stays so (CamCraftLabs#1602): the line is only kept for the
/// listener, which runs after the press.
pub(super) fn say(now: &Value, line: &str, log: &[String]) -> Result<(), PluginError> {
    if !step::listened()?.is_of_other(now) {
        return status(line);
    }
    let said = unrated::said(now, line, None, None);
    user_storage::set(unrated::SAID, &said.to_string())?;
    refuse(now, line)?;
    // The panel was not cleared, so the rows of an earlier drawing count too.
    if let Some(id) = rated::design_id(now) {
        let kept = user_storage::get(unchecked::KEY)?;
        let cells = crate::panel::status(line);
        let note = unchecked::note(kept.as_deref(), &id, &LAYOUT, &cells, true);
        user_storage::set(unchecked::KEY, &note)?;
    }
    draw_over(crate::runlog::rows(log))
}

/// Keeps the tables of the drawn `cells`; gives the cells with the rows that a page can add. Tables
/// that are too long or have no room in the user storage are not kept, and stay as they are.
pub(super) fn keep(cells: &[(String, Cell)]) -> Result<Vec<(String, Cell)>, PluginError> {
    note(cells)?;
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
pub(super) fn draw_over(cells: Vec<(String, Cell)>) -> Result<(), PluginError> {
    let cells = std::mem::ManuallyDrop::new(to_wit(cells));
    ui::set_data(PANEL, &cells)
}

/// Draws the page of the design `now` names over the panel of the rated one, which is not cleared: its rows
/// keep their ids for the way back. It writes at most `most` cells. `false` when no tables are kept, as by a
/// version before.
pub(super) fn enter(now: &Value, most: usize) -> Result<bool, PluginError> {
    let Some(counts) = user_storage::get(lists::COUNTS)? else {
        return Ok(false);
    };
    let said = stored(unrated::SAID)?;
    let (on, say) = (user_storage::get(on::KEY)?, user_storage::get(listen::SAY)?);
    let drawn = (on.as_deref(), say.as_deref(), None);
    let mut cells = lists::entered(now, said.as_ref(), shape, drawn);
    let rows = kept_rows::at_least(own_rows(now)?, Some(&counts), &lists::TABLES);
    unchecked::only_within(&mut cells, &LAYOUT, rows, most);
    draw_over(cells)?;
    Ok(true)
}

/// Draws the tables for the design `now` names, and gives whether there was something to draw. The
/// step into the workspace (`entered`) has fuel for a short list of the rating alone. It writes no storage, so
/// a listener may call it.
pub(super) fn draw(state: &Listen, now: &Value, entered: bool) -> Result<bool, PluginError> {
    let counts = user_storage::get(lists::COUNTS)?;
    // The texts are long, so they are read for the way back alone.
    let own = state.shown.is_some() && state.shown == rated::design_id(now);
    // Tables that are not kept, as of a version before, stay as they are on their own design.
    if own
        && counts
            .as_ref()
            .is_none_or(|c| entered && !kept_rows::few(c))
    {
        return Ok(false);
    }
    let rows = if own {
        user_storage::get(lists::KEY)?
    } else {
        None
    };
    let (said, on) = (stored(unrated::SAID)?, user_storage::get(on::KEY)?);
    let drawn = (on.as_deref(), rows.as_deref(), None);
    let mut cells = lists::heard(state, now, said.as_ref(), drawn);
    if !own {
        let rows = kept_rows::at_least(own_rows(now)?, counts.as_deref(), &lists::TABLES[1..]);
        unchecked::under_within(&mut cells, rows, LISTENER_CELLS);
    }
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
