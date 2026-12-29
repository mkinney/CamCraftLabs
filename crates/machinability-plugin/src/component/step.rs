//! The buttons of the tab Fix (CamCraftLabs#1386): **Fix this** becomes the call of the fix that the
//! step names, and **Back**, **Next**, **Why?** and **Other way** draw the panel again. A button
//! that cannot work now changes nothing and says so in one plain line.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{log, ui_v2 as ui, user_storage};
use super::{bodies, data, draw, fingerprint, keep, load, run, say, shown, status, stored, token};
use crate::list::{Model, Saved};
use crate::options::{self, PANEL};
use crate::steps::{self, Steps};
use crate::text::t;
use serde_json::{Value, json};

/// The entry that a press of **Fix this** on a step without a button runs: it only says so.
pub(super) const NO_BUTTON: &str = "step-no-button";

/// The entry and parameters to run: a press of **Fix this** (a panel event of the entry `fix`)
/// runs the fix of the step that the panel shows, and one of **Fix chosen** the way that the list
/// names under the chosen row; every other call is as it came.
pub(super) fn resolve(entry: String, params: Value) -> Result<(String, Value), PluginError> {
    if !options::is_panel_event(&params) {
        return Ok((entry, params));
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

/// Whether the kept rating is of the design as it is now: its shape and the plugin's data in it.
pub(super) fn is_current(now: &Value) -> Result<bool, PluginError> {
    let rated = crate::rated::of_design(stored("ratings")?.as_ref(), now).unwrap_or(Value::Null);
    let used = rated.get("data").and_then(Value::as_str);
    Ok(crate::rated::is_current(&rated, fingerprint().as_deref())
        && crate::rated::same_data(used, data))
}

/// [`draw`] for a click on the kept panel of the design `now` names: when the design is no longer
/// the one that was checked, the top says so in place of the old answer (CamCraftLabs#1386).
pub(super) fn draw_kept(now: &Value, saved: &Saved) -> Result<(), PluginError> {
    draw_kept_with(now, saved, false)
}

/// [`draw_kept`] with the status marked as the line of the drawn jaws (CamCraftLabs#1546): the
/// listener drops that line when no fixture body is there.
pub(super) fn draw_kept_with(now: &Value, saved: &Saved, jaws: bool) -> Result<(), PluginError> {
    if is_current(now)? {
        note_status(now, &saved.status, jaws)?;
        return draw(saved);
    }
    let mut old = saved.clone();
    if let Some(steps) = old.model.steps.as_mut() {
        steps.old = true;
    }
    draw(&old)
}

/// Notes `text` as the status of the rating of the design `now` names: the listener runs after each
/// press and shows it again. Else it would say the rating's own "Blue on the part" after **Show jaws**,
/// which selects nothing, or after a click on another finding (CamCraftLabs#1546). A panel that was kept
/// while the design was another one has the line for that, which is not so on the rated shape. With
/// `jaws`, `text` is the line of the drawn jaws: it stands only while a fixture body is there, and
/// the listener drops it then; a press that notes another status clears the mark (CamCraftLabs#1546).
fn note_status(now: &Value, text: &str, jaws: bool) -> Result<(), PluginError> {
    let all = stored("ratings")?.filter(|_| text != t("status.stale"));
    let (text, jaws) = jaws_mark(all.as_ref(), now, text, jaws)?;
    let noted = all.and_then(|all| crate::rated::with_status(&all, now, &text, jaws));
    let Some(noted) = noted else { return Ok(()) };
    user_storage::set("ratings", &noted.to_string())?;
    let shown = stored("shown")?;
    super::keep_listener(Some(&noted), shown.as_ref().and_then(Value::as_str))
}

/// The mark of the jaws' line: `jaws` when the press says so. Else the mark stands only when this
/// very status is noted again and a fixture body is still there (**Show all** after **Show jaws**);
/// when the jaws are gone, the rating's plain line stands instead (CamCraftLabs#1546). A design
/// that cannot be measured keeps the mark, as before.
fn jaws_mark(
    all: Option<&Value>,
    now: &Value,
    text: &str,
    jaws: bool,
) -> Result<(String, bool), PluginError> {
    if jaws {
        return Ok((text.to_string(), true));
    }
    let rated = all.and_then(|all| crate::rated::of_design(Some(all), now));
    let kept = rated.as_ref().is_some_and(|r| {
        r.get("jaws") == Some(&Value::Bool(true))
            && r.get("status").and_then(Value::as_str) == Some(text)
    });
    if !kept {
        return Ok((text.to_string(), false));
    }
    let drawn = bodies()
        .map(|all| all.iter().any(|b| machinability::jaws::is_drawn(b)))
        .unwrap_or(true);
    if drawn {
        Ok((text.to_string(), true))
    } else {
        Ok((t("status.rated").to_string(), false))
    }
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
    saved.status = if current {
        steps.resting()
    } else {
        t("status.stale").to_string()
    };
    let step = steps.now().map(|s| s.rule_id.clone());
    let reply = json!({
        "moved": true,
        "step": steps.at + 1,
        "of": steps.list.len(),
        "rule": step,
        "why": steps.why,
        "fix": steps.way().map(|w| w.entry.clone()),
        "status": saved.status,
    });
    if current {
        select(&saved.model, matches!(entry, steps::BACK | steps::NEXT));
    }
    keep(&now, &saved)?;
    draw_kept(&now, &saved)?;
    shown(&now)?;
    Ok(reply)
}
