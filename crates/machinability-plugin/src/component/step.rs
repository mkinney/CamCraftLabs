//! The buttons of the tab Fix (CamCraftLabs#1386): **Fix this** becomes the call of the fix that the
//! step names, and **Back**, **Next**, **Why?** and **Other way** draw the panel again. A button
//! that cannot work now changes nothing and says so in one plain line.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::log;
use super::craft::plugin::types::PluginError;
use super::quiet::{self, ui, user_storage};
use super::{
    bodies, data, draw, fingerprint, keep, lists, load, run, say, shape, shown, status, stored,
    token,
};
use crate::jaws_line;
use crate::list::{Model, Saved};
use crate::listen::{self, Listen};
use crate::options::{self, PANEL};
use crate::steps::{self, Steps};
use crate::text::t;
use serde_json::{Value, json};

/// The entry that a press of **Fix this** on a step without a button runs, and each press that needs a rating
/// on a design without a current one: it only says so.
pub(super) const NO_BUTTON: &str = "step-no-button";

/// The rating that the panel shows, as the listener reads it.
pub(super) fn listened() -> Result<Listen, PluginError> {
    let text = user_storage::get(listen::KEY)?;
    Ok(listen::read(text.as_deref()).unwrap_or_default())
}

/// The id of the design `token` names, when the rating that the panel shows is of it: the kept panel of any
/// other design is not used (CamCraftLabs#1597).
pub(super) fn rated_id(token: &Value) -> Option<String> {
    let own = listened().is_ok_and(|l| l.is_of(token));
    crate::rated::design_id(token).filter(|_| own)
}

/// Drops the earlier rating of the design `now` names when it is not the current one: the panel is drawn
/// without it, and the listener must not take it for the rating that shows.
pub(super) fn forget(now: &Value) -> Result<(), PluginError> {
    let kept = crate::rated::of_design(stored("ratings")?.as_ref(), now);
    if kept.is_some() && rated_id(now).is_none() {
        super::store_rating(now, Value::Null)?;
    }
    Ok(())
}

/// Whether the panel event `params` of `entry` needs a rating that the open design does not have. A click on a
/// sentence, or a fix without a chosen row, says itself what to do.
fn no_check(entry: &str, params: &Value) -> Result<bool, PluginError> {
    let row = params.get("row").and_then(Value::as_str);
    let needs = match entry {
        "show" => row.is_some_and(|r| {
            crate::ways::picked(r).is_some()
                || crate::other_sides::picked(r).is_some()
                || crate::report::parse_row(r).is_ok()
        }),
        steps::FIX | "fix-all" => true,
        fix if fix.starts_with(steps::FIX) => {
            let last = stored("row")?.and_then(|v| v.as_str().map(String::from));
            crate::rated::row(params, last).is_some()
        }
        other => crate::on::needs_check(other),
    };
    Ok(needs && rated_id(&token()?).is_none())
}

/// The entry and parameters to run: a press of **Fix this** (a panel event of the entry `fix`)
/// runs the fix of the step that the panel shows, and one of **Fix chosen** the way that the list
/// names under the chosen row; every other call is as it came.
pub(super) fn resolve(entry: String, params: Value) -> Result<(String, Value), PluginError> {
    if !options::is_panel_event(&params) {
        return Ok((entry, params));
    }
    if no_check(&entry, &params)? {
        return Ok((NO_BUTTON.into(), params));
    }
    if entry == crate::ways::ROUND {
        return chosen(entry, params);
    }
    if entry != steps::FIX {
        return Ok((entry, params));
    }
    let saved = load(&token()?).unwrap_or_default();
    let steps = saved.and_then(|s| s.model.steps);
    Ok(match steps.as_ref().and_then(Steps::way) {
        Some(way) => {
            let event = json!({"panel": PANEL, "event": "press", "row": way.row});
            (way.entry.clone(), event)
        }
        None => (NO_BUTTON.into(), params),
    })
}

/// The way that **Fix chosen** takes on the row of its event. Without one the entry `entry` says why.
fn chosen(entry: String, params: Value) -> Result<(String, Value), PluginError> {
    let last = stored("row")?.and_then(|v| v.as_str().map(String::from));
    let Some(row) = crate::rated::row(&params, last) else {
        return Ok((entry, params));
    };
    let Some(mut saved) = load(&token()?).unwrap_or_default() else {
        return Ok((entry, params));
    };
    if saved.chosen.as_deref() != Some(&row) {
        (saved.way, saved.chosen) = (0, Some(row));
    }
    Ok(match crate::ways::chosen(&saved) {
        Some(way) => {
            let event = json!({"panel": PANEL, "event": "press", "row": way.row});
            (way.entry.clone(), event)
        }
        None => (entry, params),
    })
}

/// Selects the faces of the step that `model` shows, so that they are blue on the part, and with
/// `fit` frames them. Only while the design has the rated shape: a command that SolidCraft refuses
/// would fail the whole call ("Refused calls poison the transaction", 0.60.2
/// `docs/plugin-runtime.md`).
pub(super) fn select(model: &Model, fit: bool) {
    // The step of a program's call shows nowhere: what the user selected stays.
    if quiet::on() {
        return;
    }
    let Some(step) = model.steps.as_ref().and_then(Steps::now) else {
        return;
    };
    let selected = bodies().and_then(|all| {
        match crate::select_params(&step.row, &machinability::jaws::parts(&all)) {
            Ok(args) => run("select.set", &args).map(|_| true),
            Err(_) => Ok(false),
        }
    });
    let done = match selected {
        Ok(true) if fit => run("view.fit", &json!({})).map(|_| ()),
        Ok(_) => Ok(()),
        Err(e) => Err(e),
    };
    if let Err(e) = done {
        let why = format!("machinability: the step's faces are not selected ({e:?})");
        say(log::Level::Warn, &why);
    }
}

/// After a fix: the panel stays at its step, and the status counts places; `text` stands when the
/// panel had no steps before. With `more`, the fix left corners or made a new finding, and the tab
/// Fix keeps `text`.
pub(super) fn after_fix(now: &Value, model: &mut Model, text: &str, more: bool) -> String {
    let old = load(now).unwrap_or_default();
    old.and_then(|old| steps::follow(&old.model, model, more.then_some(text)))
        .unwrap_or_else(|| text.to_string())
}

/// Whether the rating that the panel shows is of the design as it is now: its shape and the plugin's data in
/// it.
pub(super) fn is_current(now: &Value) -> Result<bool, PluginError> {
    if rated_id(now).is_none() {
        return Ok(false);
    }
    is_rated(now, fingerprint().as_deref())
}

/// [`is_current`] for the shape whose fingerprint is `shape`.
fn is_rated(now: &Value, shape: Option<&str>) -> Result<bool, PluginError> {
    let rated = crate::rated::of_design(stored("ratings")?.as_ref(), now).unwrap_or(Value::Null);
    let used = rated.get("data").and_then(Value::as_str);
    Ok(crate::rated::is_current(&rated, shape) && crate::rated::same_data(used, data))
}

/// [`draw`] for a click on the kept panel of the design `now` names: when the design is no longer
/// the one that was checked, the top says so in place of the old answer (CamCraftLabs#1386). The line
/// of the jaws is drawn only while they are in the design (jaws_line.rs, CamCraftLabs#1546); what is
/// kept and noted does not change with them, so a Redo of **Show jaws** has its line again. Gives the
/// status that it drew.
pub(super) fn draw_kept(now: &Value, saved: &Saved) -> Result<String, PluginError> {
    let shape = shape();
    let mut drawn = saved.clone();
    drawn.status = jaws_line::now(&saved.status, saved.jaws.as_ref(), shape.as_ref()).into();
    if is_rated(now, shape.as_ref().map(|s| s.fingerprint.as_str()))? {
        note_status(now, saved)?;
    } else {
        // "Rated the design as it is now" is not so on a changed one.
        if drawn.status == t("status.rated") {
            drawn.status = t("status.stale").into();
        }
        if let Some(steps) = drawn.model.steps.as_mut() {
            steps.old = true;
        }
    }
    draw(&drawn)?;
    Ok(drawn.status)
}

/// Notes the status of `saved` as that of the rating of the design `now` names: the listener runs after
/// each press and shows it again. Else it would say the rating's own "Blue on the part" after **Show
/// jaws**, which selects nothing, or after a click on another finding (CamCraftLabs#1546). A panel that
/// was kept while the design was another one has the line for that, which is not so on the rated shape.
pub(super) fn note_status(now: &Value, saved: &Saved) -> Result<(), PluginError> {
    let (text, jaws) = (saved.status.as_str(), saved.jaws.as_ref());
    let all = stored("ratings")?.filter(|_| text != t("status.stale"));
    let noted = all.and_then(|all| crate::rated::with_status(&all, now, text, jaws));
    let Some(noted) = noted else { return Ok(()) };
    user_storage::set("ratings", &noted.to_string())?;
    let shown = stored("shown")?;
    super::keep_listener(Some(&noted), shown.as_ref().and_then(Value::as_str))
}

/// The button `entry` of the tab Fix.
pub(super) fn press(entry: &str) -> Result<Value, PluginError> {
    let now = token()?;
    let refuse = |line: &str| -> Result<Value, PluginError> {
        status(line)?;
        ui::show_panel(PANEL, true)?;
        Ok(json!({"moved": false, "applied": false, "status": line}))
    };
    let mut saved: Saved = match load(&now) {
        Ok(Some(saved)) => saved,
        // The rating of another design stays the current one: its panel is whole when the user goes back.
        Ok(None) if listened()?.current.is_some() => {
            let line = t("step.press");
            lists::refuse(&now, line)?;
            ui::show_panel(PANEL, true)?;
            return Ok(json!({"moved": false, "applied": false, "status": line}));
        }
        Ok(None) => return refuse(t("status.not_rated_yet")),
        Err(why) => return refuse(&why),
    };
    let Some(steps) = saved.model.steps.as_mut() else {
        return refuse(t("step.old"));
    };
    if entry == NO_BUTTON {
        let line = match steps.now() {
            Some(_) => t("step.no_button"),
            None => steps.nothing(),
        };
        return refuse(line);
    }
    if let Err(line) = steps.press(entry) {
        return refuse(line);
    }
    let current = is_current(&now)?;
    // On a changed design nothing is selected, and "The design has changed" is only drawn, never kept: an
    // Undo brings the rated design back, and neither that line nor "Blue on the part" is so on it
    // (CamCraftLabs#1546).
    let (kept, says) = if current {
        (steps.resting(), steps.resting())
    } else {
        (t("status.rated").into(), t("status.stale").into())
    };
    saved.status = kept;
    let step = steps.now().map(|s| s.rule_id.clone());
    let reply = json!({
        "moved": true,
        "step": steps.at + 1,
        "of": steps.list.len(),
        "rule": step,
        "why": steps.why,
        "fix": steps.way().map(|w| w.entry.clone()),
        "status": says,
    });
    if current {
        select(&saved.model, matches!(entry, steps::BACK | steps::NEXT));
    }
    keep(&now, &saved)?;
    if !current {
        note_status(&now, &saved)?;
    }
    saved.status = says;
    draw_kept(&now, &saved)?;
    shown(&now)?;
    Ok(reply)
}
