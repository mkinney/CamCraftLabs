//! **Show jaws** (CamCraftLabs#1085): draws the vise jaws of the ways to hold round the part as
//! fixture bodies (`Fixture: ...`), in one undo step; a second press takes the old ones out and
//! draws new ones. The design's own bodies are exported without the fixtures, so the rating, the
//! mass and the setup plan never count them (rated.rs leaves them out of the fingerprint too).
//! The rules are jaws.rs, tested natively; the commands are `machinability::jaws_script`.
//! Provenance: our own code against SolidCraft's plugin contract (wit/plugin.wit, world
//! `machinability`), v0.60.2.

use super::apply::FixFailed;
use super::craft::plugin::types::PluginError;
use super::craft::plugin::{files, ui};
use super::{bodies, invalid, run, status, stored};
use crate::options::PANEL;
use crate::text::tf;
use crate::{STEP_FILE, WORK_GRANT, jaws};
use machinability::brep::Brep;
use machinability::jaws::{Sizes, is_drawn, parts};
use machinability::jaws_script::{self, Names};
use machinability_web::step::{DEFLECTION, MAX_TRIANGLES, ReadError, read_capped};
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
        return Err(undrawn(invalid(
            "bodies",
            super::super::text::t("error.jaws.noparts"),
        )));
    }
    // The settings of the rating (CamCraftLabs#1273): the plugin's stored settings — which a
    // tool rating saves, and a panel press uses — with the design's intent on top, the merge
    // `rate` makes (#395), so the button and the rating agree.
    let values = stored("settings")
        .map_err(undrawn)?
        .unwrap_or_else(|| json!({}));
    let (s, _, _) = super::intent::settings(&values).map_err(undrawn)?;
    let sizes = Sizes::load().map_err(|e| undrawn(invalid("jaws", e)))?;
    export(STEP_FILE, &all, &parts).map_err(undrawn)?;
    let text = crate::step_from_bytes(files::read_file(WORK_GRANT, STEP_FILE).map_err(undrawn)?);
    // Too large: the words and the advice of the rating (`rate_within`), in the user's language.
    let brep: Brep = read_capped(&text, DEFLECTION, MAX_TRIANGLES).map_err(|e| {
        undrawn(match e {
            ReadError::TooLarge { most } => {
                PluginError::Unsupported(tf("error.too_large", &[("most", &most)]))
            }
            ReadError::Other(e) => invalid("step", e),
        })
    })?;
    let name = match parts.as_slice() {
        [one] => one.clone(),
        _ => super::super::text::t("report.design").to_string(),
    };
    let analysis =
        machinability::analyze(&name, &brep, &s).map_err(|e| undrawn(invalid("analyze", e)))?;
    let (setup, kind) = jaws::pick(&analysis, params).map_err(|e| undrawn(invalid("jaws", e)))?;
    let drawn = jaws::draw(&brep, setup, kind, &s, &sizes, &analysis)
        .map_err(|e| undrawn(invalid("jaws", e)))?;
    let script = jaws_script::commands(&drawn, &sizes, &old);
    let mut names = Names::new();
    draw_script(&script, &mut names).map_err(drawing)?;
    let line = jaws::status(&drawn);
    status(&line).map_err(drawing)?;
    ui::show_panel(PANEL, true).map_err(drawing)?;
    Ok(jaws::reply(&drawn, &jaws::drawn(&drawn, &names), &line))
}

/// Exports the part to `file` in the work folder: the bodies `parts` of a design that also has
/// fixtures in `all`, else the whole design.
pub(super) fn export(file: &str, all: &[String], parts: &[String]) -> Result<(), PluginError> {
    let path = format!("grant:{WORK_GRANT}/{file}");
    if parts.len() < all.len() {
        run("file.export", &json!({"bodies": parts, "path": path}))?;
    } else {
        run("file.export_step", &json!({"path": path}))?;
    }
    Ok(())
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
