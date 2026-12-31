//! What the panel shows and what is kept of it: the cells, the status and its note, the record that
//! the listener reads (stale.rs) and the panel in the work folder (kept.rs, CamCraftLabs#1386).
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{files, ui_v2 as ui, user_storage};
use super::lists::keep_for;
use super::{fingerprint, invalid, language, stored, to_wit, token};
use crate::kept::{self, Failed, Kept};
use crate::layout::LAYOUT;
use crate::options::PANEL;
use crate::stale::{self, Last};
use crate::text::t;
use crate::{lists, mold_rows};
use plugin_panel::lines::Tab;
use plugin_panel::{Cell, unchecked};
use serde_json::{Value, json};

/// The user-storage key of the status text that the last edit entry drew (a check, a click, a
/// fix, Make mold, Export report or a refusal; not the listener, which cannot write). It is the
/// panel's own status, not the check record's, which Make mold, Export report and a refusal do
/// not change. The listener's texts are not in it: `report::shown_over` adds them.
const SHOWN_KEY: &str = "status_shown";

/// The noted status; none when no edit entry ever drew the panel.
pub(super) fn noted() -> Result<Option<String>, PluginError> {
    Ok(stored(SHOWN_KEY)?.and_then(|v| v.as_str().map(String::from)))
}

/// The rows that can stand in the panel of the design `now` names (plugin_panel::unchecked).
pub(super) fn own_rows(now: &Value) -> Result<unchecked::Rows, PluginError> {
    let kept = user_storage::get(unchecked::KEY)?;
    let id = machinability_plugin::rated::design_id(now).unwrap_or_default();
    Ok(unchecked::rows(kept.as_deref(), &id, &LAYOUT))
}

/// Notes the rows of `cells`, drawn in the panel of the open design; `over` when it was not cleared.
fn note_rows(cells: &[(String, Cell)], over: bool) -> Result<(), PluginError> {
    let Some(id) = machinability_plugin::rated::design_id(&token()?) else {
        return Ok(());
    };
    let kept = user_storage::get(unchecked::KEY)?;
    let note = unchecked::note(kept.as_deref(), &id, &LAYOUT, cells, over);
    user_storage::set(unchecked::KEY, &note)
}

/// Clears the panel and draws `cells` whose status is `status` (`set-data` cannot take a row
/// away).
pub(super) fn draw(cells: Vec<(String, Cell)>, status: &str) -> Result<(), PluginError> {
    ui::clear_data(PANEL)?;
    language::note_drawn()?;
    note_rows(&cells, false)?;
    ui::set_data(PANEL, &to_wit(cells))?;
    user_storage::set(SHOWN_KEY, &json!(status).to_string())?;
    ui::show_panel(PANEL, true)
}

/// Draws the panel of a check of the design `token` names, whose shape is `shape`, and keeps it.
pub(super) fn draw_kept(
    panel: &Kept,
    token: &Value,
    shape: Option<String>,
) -> Result<(), PluginError> {
    // The record and the language of the panel that this one takes the place of.
    let before = last_check()?.map(|last| (last, language::drawn()));
    let cells = panel.cells();
    draw(cells.clone(), &panel.status)?;
    write_kept(panel)?;
    keep_for(&cells, Last::drawn(before, panel, token, shape))
}

/// Writes `panel` to the work folder, from where [`current`] reads it, and draws nothing.
pub(super) fn write_kept(panel: &Kept) -> Result<(), PluginError> {
    let bytes = serde_json::to_vec(panel).map_err(|e| invalid("panel", e))?;
    files::write_file(crate::WORK_GRANT, kept::FILE, &bytes)
}

/// The user-storage key of why the last check did not finish.
const FAILED: &str = "failed";
/// The user-storage key of the open line of the tab Mold before the first check.
const FIRST_OPEN: &str = "mold_open";

/// Keeps why the check of the design as it is now did not finish; none forgets it.
pub(super) fn keep_failed(why: Option<(&str, &str)>) -> Result<(), PluginError> {
    match why {
        Some((problem, todo)) => {
            let page = kept::first_cells(&first_tab()?, stored("settings")?.as_ref());
            let failed = Failed::new(&token()?, (problem, todo), fingerprint(), &page);
            user_storage::set(FAILED, &json!(failed).to_string())
        }
        None => user_storage::remove(FAILED).map(|_| ()),
    }
}

/// The kept reason. Read at once, not as a JSON tree first: the listener has little fuel.
pub(super) fn failed() -> Result<Option<Failed>, PluginError> {
    Ok(user_storage::get(FAILED)?.and_then(|text| serde_json::from_str(&text).ok()))
}

/// The tab Mold before the first check, with the line open that the user opened.
pub(super) fn first_tab() -> Result<Tab, PluginError> {
    let mut tab = crate::mold_tab::first();
    tab.open = stored(FIRST_OPEN)?.and_then(|v| usize::try_from(v.as_u64()?).ok());
    Ok(tab)
}

/// Keeps the open line of [`first_tab`].
pub(super) fn keep_open(tab: &Tab) -> Result<(), PluginError> {
    user_storage::set(FIRST_OPEN, &json!(tab.open).to_string())
}

/// Draws the panel of the design `now` names, which no check has filled. SolidCraft lets the listener
/// write cells but not clear the panel, so only the user's own step into the workspace (`entered`)
/// clears it; else the cells go over all that the panel can show. The other listener empties what is left of a
/// check in the long tables (lists.rs). It keeps nothing.
pub(super) fn first(now: &Value, entered: bool) -> Result<(), PluginError> {
    let failed = failed()?.map(|f| f.as_of(now, fingerprint));
    // The settings the user chose, so the lines name them and not the defaults (#1515).
    let values = stored("settings")?;
    let values = values.as_ref();
    if entered {
        ui::clear_data(PANEL)?;
        let tab = first_tab()?;
        return draw_over(kept::unchecked_cells(
            failed.as_ref(),
            now,
            &tab,
            None,
            values,
        ));
    }
    let noted = noted()?.unwrap_or_default();
    let tab = crate::mold_tab::top();
    let mut cells = kept::unchecked_cells(failed.as_ref(), now, &tab, Some(&noted), values);
    let mut rows = own_rows(now)?;
    rows.retain(|(bind, ..)| !lists::LISTS.contains(bind));
    unchecked::only(&mut cells, &LAYOUT, rows);
    draw_over(cells)
}

/// Draws `cells` over the panel's rows. It writes nothing, so the listener may call it.
pub(super) fn draw_over(cells: Vec<(String, Cell)>) -> Result<(), PluginError> {
    // Not given back one by one: SolidCraft drops the plugin's memory when the run ends, and the listener
    // has little fuel (CamCraftLabs#1512).
    let cells = std::mem::ManuallyDrop::new(to_wit(cells));
    ui::set_data(PANEL, &cells)
}

/// The cells of the tab Mold over the panel's rows (mold_rows.rs). It writes nothing.
pub(super) fn mold_over(says: Option<&str>) -> Result<Vec<(String, Cell)>, PluginError> {
    let kept = user_storage::get(mold_rows::KEY)?;
    Ok(mold_rows::over(kept.as_deref(), says))
}

/// Takes what the check `last` says off the panel: the design `now` names has another shape, `shape`.
pub(super) fn take_off(last: &Last, now: &Value, shape: Option<&str>) -> Result<(), PluginError> {
    let shown = stale::other(last, now, stored("settings")?.as_ref());
    let mut cells = shown.map_or_else(|| last.away(now, shape), |s| s.cells);
    cells.extend(mold_over(Some(last.why_old(now, shape)))?);
    unchecked::only(&mut cells, &LAYOUT, own_rows(now)?);
    draw_over(cells)
}

/// The cells of the status `text` over the panel's rows, for the check `last` that the panel shows:
/// they replace every row of the status that the panel can show now (`report::shown_over`: the
/// noted text, the listener's texts and the `rows` of its own design) and add no empty row. It writes
/// nothing, so a read entry such as the listener may call it.
pub(super) fn status_over(
    text: &str,
    last: Option<&Last>,
    rows: &unchecked::Rows,
) -> Result<Vec<(String, Cell)>, PluginError> {
    let noted = noted()?;
    let mut shown = crate::report::shown_over(noted.as_deref(), last.map(|l| l.status.as_str()));
    if !shown.is_empty() {
        let made = last.and_then(|l| l.made.as_ref());
        shown.extend(made.map(|m| m.status.as_str()));
    }
    let mut cells = crate::report::later_status_over(text, &shown);
    unchecked::under(&mut cells, rows.clone());
    Ok(cells)
}

/// A status over the panel's rows from an edit entry (a click, a refusal, Make mold, Export
/// report): [`status_over`], then it notes `text`. Only an edit entry may call it: a read entry
/// cannot write user storage.
pub(super) fn status(text: &str) -> Result<(), PluginError> {
    let cells = status_over(text, last_check()?.as_ref(), &own_rows(&token()?)?)?;
    note_rows(&cells, true)?;
    draw_over(cells)?;
    user_storage::set(SHOWN_KEY, &json!(text).to_string())
}

pub(super) fn last_check() -> Result<Option<Last>, PluginError> {
    Ok(user_storage::get(stale::KEY)?.and_then(|text| Last::parse(&text)))
}

/// Keeps `last` as the check the panel shows; none forgets the one before.
pub(super) fn keep(last: Option<Last>) -> Result<(), PluginError> {
    match last {
        Some(l) => {
            user_storage::set(stale::KEY, &l.to_json().to_string())?;
            user_storage::set(lists::DESIGN, &json!(l.document_id).to_string())?;
        }
        None => {
            user_storage::remove(stale::KEY)?;
            user_storage::remove(lists::DESIGN)?;
        }
    }
    Ok(())
}

/// The kept panel when it is of the open design as it is now. `Err` is the plain line that says why
/// there is none; what another design or another shape has of the check is then taken off the panel.
pub(super) fn current() -> Result<Result<Kept, String>, PluginError> {
    let (last, now, shape) = (last_check()?, token()?, fingerprint());
    if let Some(line) = stale::refused(last.as_ref(), &now, shape.as_deref()) {
        if let Some(last) = &last {
            take_off(last, &now, shape.as_deref())?;
        }
        return Ok(Err(line));
    }
    let bytes = files::read_file(crate::WORK_GRANT, kept::FILE);
    let panel = bytes.ok().and_then(|b| kept::parse(&b));
    Ok(panel.ok_or_else(|| t("step.old").into()))
}
