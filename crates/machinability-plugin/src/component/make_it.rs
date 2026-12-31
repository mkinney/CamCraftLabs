//! **Make it** (CamCraftLabs#1295): the panel's button opens the dialog with the last answers, the
//! dialog's run rates the design and makes its page, and a click on a line opens its why. The form
//! and the texts are make_it.rs, tested natively.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{control, files, forms};
use super::quiet::{self, user_storage};
use super::tell::tell_panel;
use super::{bodies, draw, draw_kept, invalid, keep, load, rate_run, shown, stored, token};
use crate::make_it::{self, FILE, KEY};
use crate::options::PANEL;
use crate::text::{t, tf};
use serde_json::{Value, json};

/// The panel's button: opens the dialog, filled with the last answers.
pub(super) fn ask() -> Result<Value, PluginError> {
    let last = stored(KEY)?.unwrap_or_else(|| json!({}));
    forms::open(make_it::ENTRY, &last.to_string())?;
    Ok(json!({ "opened": make_it::ENTRY }))
}

/// The dialog's run: rates the design, so the page is of the shape that is open, makes the page,
/// writes it to the work folder and shows it in its tab.
pub(super) fn make(params: &Value) -> Result<Value, PluginError> {
    let (answers, kept) = make_it::answers(params).map_err(|e| invalid("answers", e))?;
    user_storage::set(KEY, &kept.to_string())?;
    // An empty design fails the rating before any change: the panel says why, as Check part
    // does, instead of SolidCraft's "did not run" box (CamCraftLabs#1515).
    let press = json!({ "panel": PANEL });
    let settings = if quiet::on() { params } else { &press };
    let (mut reply, rated) = match rate_run(settings, false) {
        Ok(ok) => ok,
        // A cancel is no failed rating: the rating that stands stays, as after Check part.
        Err(PluginError::Cancelled) => return Err(PluginError::Cancelled),
        Err(e) => return tell_panel(crate::make_it::ENTRY, &e),
    };
    control::progress(0.6, t("progress.make_it"));
    let name = match machinability::jaws::parts(&bodies()?).as_slice() {
        [one] => one.clone(),
        _ => t("report.design").to_string(),
    };
    let sheet = make_it::sheet_of(&rated.brep, &name, &rated.settings, &answers)
        .map_err(PluginError::Unsupported)?;
    files::write_file(crate::WORK_GRANT, FILE, make_it::html(&sheet).as_bytes())?;
    let now = token()?;
    let name = super::read::full_name(FILE)?;
    let status = tf("status.make_it", &[("file", &name)]);
    if let Ok(Some(mut saved)) = load(&now) {
        saved.model.make_it = Some(make_it::tab(&sheet));
        saved.status = status.clone();
        keep(&now, &saved)?;
        draw(&saved)?;
        shown(&now)?;
    }
    reply["make_it"] = serde_json::to_value(&sheet).map_err(|e| invalid("page", e))?;
    reply["status"] = json!(status);
    reply["saved"] = json!(FILE);
    Ok(reply)
}

/// A click on line `n` of the tab.
pub(super) fn open(n: usize) -> Result<Value, PluginError> {
    let now = token()?;
    let nothing = json!({ "selected": null });
    let Ok(Some(mut saved)) = load(&now) else {
        return Ok(nothing);
    };
    let Some(tab) = saved.model.make_it.take() else {
        return Ok(nothing);
    };
    let tab = make_it::clicked(&tab, n);
    let reply = json!({ "selected": null, "why": tab.open });
    saved.model.make_it = Some(tab);
    keep(&now, &saved)?;
    draw_kept(&now, &saved)?;
    shown(&now)?;
    Ok(reply)
}
