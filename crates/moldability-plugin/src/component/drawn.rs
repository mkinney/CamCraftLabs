//! What the panel shows and what is kept of it: the cells, the status and its note, the record that
//! the listener reads (stale.rs) and the panel in the work folder (kept.rs, CamCraftLabs#1386).
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{files, ui, user_storage};
use super::{fingerprint, invalid, stored, to_wit, token};
use crate::kept::{self, Kept};
use crate::options::PANEL;
use crate::stale::{self, Last};
use crate::text::t;
use plugin_panel::Cell;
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

/// Clears the panel and draws `cells` whose status is `status` (`set-data` cannot take a row
/// away).
pub(super) fn draw(cells: Vec<(String, Cell)>, status: &str) -> Result<(), PluginError> {
    ui::clear_data(PANEL)?;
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
    draw(panel.cells(), &panel.status)?;
    let bytes = serde_json::to_vec(panel).map_err(|e| invalid("panel", e))?;
    files::write_file(crate::WORK_GRANT, kept::FILE, &bytes)?;
    keep(Last::new(token, shape, &panel.status).map(|l| l.with_steps(&panel.steps)))
}

/// Draws `cells` over the panel's rows. It writes nothing, so the listener may call it.
pub(super) fn draw_over(cells: Vec<(String, Cell)>) -> Result<(), PluginError> {
    ui::set_data(PANEL, &to_wit(cells))
}

/// The cells of the status `text` over the panel's rows, for the check `last` that the panel shows:
/// they replace every row of the status that the panel can show now (`report::shown_over`: the
/// noted text and the listener's texts) and add no empty row. It writes nothing, so a read entry
/// such as the listener may call it.
pub(super) fn status_over(
    text: &str,
    last: Option<&Last>,
) -> Result<Vec<(String, Cell)>, PluginError> {
    let noted = noted()?;
    let shown = crate::report::shown_over(noted.as_deref(), last.map(|l| l.status.as_str()));
    Ok(crate::report::later_status_over(text, &shown))
}

/// A status over the panel's rows from an edit entry (a click, a refusal, Make mold, Export
/// report): [`status_over`], then it notes `text`. Only an edit entry may call it: a read entry
/// cannot write user storage.
pub(super) fn status(text: &str) -> Result<(), PluginError> {
    draw_over(status_over(text, last_check()?.as_ref())?)?;
    user_storage::set(SHOWN_KEY, &json!(text).to_string())
}

pub(super) fn last_check() -> Result<Option<Last>, PluginError> {
    Ok(stored(stale::KEY)?.and_then(|v| Last::from_json(&v)))
}

/// Keeps `last` as the check the panel shows; none forgets the one before.
pub(super) fn keep(last: Option<Last>) -> Result<(), PluginError> {
    match last {
        Some(l) => user_storage::set(stale::KEY, &l.to_json().to_string())?,
        None => {
            user_storage::remove(stale::KEY)?;
        }
    }
    Ok(())
}

/// The kept panel when it is of the design as it is now. `Err` is the plain line that says why
/// there is none; the answer and the steps of another shape are then taken off the panel.
pub(super) fn current() -> Result<Result<Kept, &'static str>, PluginError> {
    let Some(last) = last_check()? else {
        return Ok(Err(t("status.not_checked_yet")));
    };
    if !last.is_of_shape(fingerprint().as_deref()) {
        draw_over(last.take_away())?;
        return Ok(Err(last.why_old(&token()?)));
    }
    let bytes = files::read_file(crate::WORK_GRANT, kept::FILE);
    let panel = bytes.ok().and_then(|b| kept::parse(&b));
    Ok(panel.ok_or_else(|| t("step.old")))
}
