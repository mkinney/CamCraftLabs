//! The buttons of the tab Fix (CamCraftLabs#1386): **Fix this** runs the fix that the step names,
//! and **Back**, **Next**, **Why?** and **Other way** draw the panel again. A button that cannot
//! work now changes nothing and says so in one plain line.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2, after the machinability
//! plugin's component/step.rs.

use super::craft::plugin::log;
use super::craft::plugin::types::PluginError;
use super::drawn::{
    current, draw, draw_kept, first_tab, keep_failed, keep_open, last_check, status,
};
use super::quiet::{self, ui};
use super::{apply, fingerprint, run, say, selection, stored, token};
use crate::fix::Kind;
use crate::kept;
use crate::options::PANEL;
use crate::stale;
use crate::steps::{self, Steps};
use crate::text::t;
use plugin_panel::lines;
use serde_json::{Value, json};

/// A press that changes nothing: the status says why.
fn refuse(line: &str) -> Result<Value, PluginError> {
    status(line)?;
    ui::show_panel(PANEL, true)?;
    Ok(json!({"moved": false, "applied": false, "status": line}))
}

/// Whether the press of `entry` needs a check that the open design does not have (CamCraftLabs#1597). A call
/// of a script is no press: its fixes check the design themselves.
pub(super) fn no_check(entry: &str, params: &Value) -> Result<bool, PluginError> {
    if !crate::options::is_panel_event(params) || !stale::needs_check(entry) {
        return Ok(false);
    }
    let last = last_check()?;
    Ok(stale::refused(last.as_ref(), &token()?, fingerprint().as_deref()).is_some())
}

/// Such a press: nothing is changed, and the panel says why.
pub(super) fn not_checked() -> Result<Value, PluginError> {
    refuse(&current()?.err().unwrap_or_else(|| t("step.press").into()))
}

/// Selects the faces of the step that `steps` shows, so that they are blue on the part, and with
/// `fit` frames them. Only while the design has the checked shape: a command that SolidCraft
/// refuses would fail the whole call.
pub(super) fn select(steps: &Steps, fit: bool) {
    // The step of a program's call shows nowhere: what the user selected stays.
    if quiet::on() {
        return;
    }
    let Some(step) = steps.now().filter(|s| steps::has_faces(&s.row)) else {
        return;
    };
    let selected = selection(&step.row).and_then(|args| match args {
        Ok(args) => run("select.set", &args).map(|_| true),
        Err(_) => Ok(false),
    });
    let done = match selected {
        Ok(true) if fit => run("view.fit", &json!({})).map(|_| ()),
        Ok(_) => Ok(()),
        Err(e) => Err(e),
    };
    if let Err(e) = done {
        let why = format!("moldability: the step's faces are not selected ({e:?})");
        say(log::Level::Warn, &why);
    }
}

/// **Fix this**: the fix of the step shown, as its button in the tab All makes it.
pub(super) fn fix() -> Result<Value, PluginError> {
    let panel = match current()? {
        Ok(panel) => panel,
        Err(line) => return refuse(&line),
    };
    let entry = match panel.steps.button() {
        Ok(entry) => entry,
        Err(line) => return refuse(line),
    };
    // The fix checks with the stored settings: a check that a script ran with others is not theirs.
    let saved = stored("settings")?.unwrap_or_else(|| json!({}));
    if !crate::language::same_check(&panel.values, &saved) {
        return refuse(t("step.settings"));
    }
    let kind = if entry == "fix-draft" {
        Kind::Draft
    } else {
        Kind::Corners
    };
    apply::fix(&json!({"panel": PANEL, "event": "press"}), kind)
}

/// A click on line `k` of the advice for the pour: it opens or closes, and nothing is selected.
pub(super) fn pour(k: usize) -> Result<Value, PluginError> {
    let mut panel = match current()? {
        Ok(panel) => panel,
        Err(line) => return refuse(&line),
    };
    let open = panel.pour.press(k);
    draw_kept(&panel, &token()?, fingerprint())?;
    Ok(json!({"selected": null, "pour": k + 1, "open": open}))
}

/// A click on line `n` of the tab Make mold: its full text opens or closes. It can be read before
/// the first check too, which keeps no panel in the work folder.
pub(super) fn mold(n: usize) -> Result<Value, PluginError> {
    if last_check()?.is_none() {
        let tab = lines::clicked(&first_tab()?, n);
        keep_open(&tab)?;
        keep_failed(None)?;
        draw(kept::first_cells(&tab, stored("settings")?.as_ref()), "")?;
        return Ok(json!({"selected": null, "mold": n, "open": tab.open.is_some()}));
    }
    let mut panel = match current()? {
        Ok(panel) => panel,
        Err(line) => return refuse(&line),
    };
    panel.mold = lines::clicked(&panel.mold, n);
    draw_kept(&panel, &token()?, fingerprint())?;
    Ok(json!({"selected": null, "mold": n, "open": panel.mold.open.is_some()}))
}

/// **Show all** (CamCraftLabs#1415): the tab All lists the findings of every line.
pub(super) fn show_all() -> Result<Value, PluginError> {
    let mut panel = match current()? {
        Ok(panel) => panel,
        Err(line) => return refuse(&line),
    };
    panel.all = true;
    draw_kept(&panel, &token()?, fingerprint())?;
    Ok(json!({"shown": "all", "lines": panel.overview.len()}))
}

/// The button `entry` that moves through the steps.
pub(super) fn press(entry: &str) -> Result<Value, PluginError> {
    let mut panel = match current()? {
        Ok(panel) => panel,
        Err(line) => return refuse(&line),
    };
    if let Err(line) = panel.steps.press(entry) {
        return refuse(line);
    }
    panel.status = panel.steps.resting();
    draw_kept(&panel, &token()?, fingerprint())?;
    select(&panel.steps, matches!(entry, steps::BACK | steps::NEXT));
    let steps = &panel.steps;
    Ok(json!({
        "moved": true,
        "step": steps.at + 1,
        "of": steps.list.len(),
        "rule": steps.now().map(|s| s.rule_id.clone()),
        "why": steps.why,
        "way": steps.way + 1,
        "fix": steps.way().and_then(|w| w.entry.clone()),
        "status": panel.status,
    }))
}
