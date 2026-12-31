//! **Show jaws** (CamCraftLabs#1085): draws the vise jaws of the ways to hold round the part as
//! fixture bodies (`Fixture: ...`), in one undo step; a second press takes the old ones out and
//! draws new ones. The design's own bodies are read without the fixtures (read.rs), and rated.rs
//! leaves them out of the fingerprint too. The jaws are placed on the part in its own axes, as it is
//! rated, and drawn where it stands (CamCraftLabs#1446).
//! The rules are jaws.rs, tested natively; the commands are `machinability::jaws_script`.
//! Provenance: our own code against SolidCraft's plugin contract (wit/plugin.wit, world
//! `machinability`), v0.60.2.

use super::apply::FixFailed;
use super::craft::plugin::log;
use super::craft::plugin::types::PluginError;
use super::craft::plugin::ui_v2 as ui;
use super::step::{draw_kept, note_status};
use super::{bodies, first_said, invalid, keep, load, read, run, say, shape, stored, token};
use crate::jaws_line::JawsLine;
use crate::options::PANEL;
use crate::placed::Part;
use crate::text::t;
use crate::{STEP_FILE, jaws};
use machinability::jaws::{Sizes, is_drawn, parts};
use machinability::jaws_script::{self, Names};
use serde_json::{Value, json};

/// A failure before the first drawing command: the design is as it was, so a press in the panel
/// ends without error and the panel says why (CamCraftLabs#1273, #315).
fn undrawn(err: PluginError) -> FixFailed {
    FixFailed {
        err,
        changed: false,
    }
}

/// A failure once the jaws are being drawn: the call must fail, so that SolidCraft takes the
/// half-drawn jaws back (CamCraftLabs#315).
fn drawing(err: PluginError) -> FixFailed {
    FixFailed { err, changed: true }
}

/// [`jaws::ENTRY`]: the whole run is one undo step — the old fixtures out, the new jaws drawn.
pub(super) fn show(params: &Value) -> Result<Value, FixFailed> {
    let all = bodies().map_err(undrawn)?;
    // Only the jaws the plugin drew: a fixture body of the user stays.
    let old: Vec<String> = all.iter().filter(|b| is_drawn(b)).cloned().collect();
    let parts = parts(&all);
    if parts.is_empty() {
        let why = if all.is_empty() {
            "error.no_body"
        } else {
            "error.jaws.noparts"
        };
        return Err(undrawn(invalid("bodies", t(why))));
    }
    // The settings of the rating (CamCraftLabs#1273): the plugin's stored settings — which a
    // tool rating saves, and a panel press uses — with the design's intent on top, the merge
    // `rate` makes (#395), so the button and the rating agree.
    let values = stored("settings")
        .map_err(undrawn)?
        .unwrap_or_else(|| json!({}));
    let (s, _, _) = super::intent::settings(&values).map_err(undrawn)?;
    let sizes = Sizes::load().map_err(|e| undrawn(invalid("jaws", e)))?;
    let mut part = read::part(STEP_FILE, &all, &parts)
        .map_err(undrawn)?
        .and_then(Part::all_read)
        .map_err(|e| undrawn(PluginError::Unsupported(e)))?;
    if part.pending {
        return Err(undrawn(PluginError::Unsupported(t("fix.place").into())));
    }
    if part.one_place().is_none() {
        // Parts of different components: the jaws go round them as they stand.
        part = Part::still(part.in_design());
    }
    let brep = &part.brep;
    let name = match parts.as_slice() {
        [one] => one.clone(),
        _ => t("report.design").to_string(),
    };
    let analysis =
        machinability::analyze(&name, brep, &s).map_err(|e| undrawn(invalid("analyze", e)))?;
    let (setup, kind) = jaws::pick(&analysis, params).map_err(|e| undrawn(invalid("jaws", e)))?;
    let mut drawn = jaws::draw(brep, setup, kind, &s, &sizes, &analysis)
        .map_err(|e| undrawn(invalid("jaws", e)))?;
    if let Some(frame) = part.one_place() {
        let (axes, origin) = frame.parts();
        drawn = drawn.moved(axes, origin);
    }
    let script = jaws_script::commands(&drawn, &sizes, &old);
    let mut names = Names::new();
    draw_script(&script, &mut names).map_err(drawing)?;
    // The view frames the part in the jaws that were drawn (CamCraftLabs#1546, the fourth window
    // test). SolidCraft's Fit frames what is selected, when something is, and a rating or a step
    // leaves its faces selected: so the selection goes first. A refused command cannot take the
    // jaws back, so the log says so.
    let framed = run("select.set", &json!({"items": []})).and_then(|_| run("view.fit", &json!({})));
    if let Err(e) = framed {
        say(
            log::Level::Warn,
            &format!("machinability: the view is not framed on the jaws ({e:?})"),
        );
    }
    let line = jaws::status(&drawn);
    let names = jaws::drawn(&drawn, &names);
    say_line(JawsLine::new(&line, &names, shape().as_ref())).map_err(drawing)?;
    ui::show_panel(PANEL, true).map_err(drawing)?;
    Ok(jaws::reply(&drawn, &names, &line))
}

/// Says the line of the jaws and keeps it with them, so that it is shown only while they are in the design
/// (jaws_line.rs, CamCraftLabs#1546): in the panel of the design, when it has one, and in the record of
/// its rating, also when the design is not as it was rated: "Blue on the part" is not so any more with
/// the selection gone. A step whose place was blue on the part says to look at the tab All instead, in
/// the panel's own language.
fn say_line(jaws: JawsLine) -> Result<(), PluginError> {
    let now = token()?;
    let Ok(Some(mut saved)) = load(&now) else {
        return first_said(&now, &jaws.line, Some(&jaws));
    };
    saved.status = jaws.line.clone();
    saved.jaws = Some(jaws);
    let language = saved.language.clone();
    machinability::text::with_language(&language, || {
        if let Some(steps) = saved.model.steps.as_mut() {
            crate::steps::places::unblue(
                &mut steps.list,
                t("step.place.blue"),
                t("step.place.all"),
            );
        }
    });
    keep(&now, &saved)?;
    note_status(&now, &saved)?;
    draw_kept(&now, &saved).map(|_| ())
}

/// Runs the script as one undo step, resolving each asked body name to the name SolidCraft gave
/// it (`created_bodies`): a name the design already takes cannot break the run.
fn draw_script(script: &jaws_script::Script, names: &mut Names) -> Result<(), PluginError> {
    for (command, params) in script {
        let (cmd, args) = jaws_script::named(command, params, names);
        let reply = run(&cmd, &args)?;
        if let Some(want) = params.get("body_name").and_then(Value::as_str)
            && let Some(given) = reply
                .get("created_bodies")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .and_then(Value::as_str)
        {
            names.insert(want.to_string(), given.to_string());
        }
    }
    Ok(())
}
