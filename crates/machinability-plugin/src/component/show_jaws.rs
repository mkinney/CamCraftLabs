//! **Show jaws** (CamCraftLabs#1085): draws the vise jaws of the ways to hold round the part as
//! fixture bodies (`Fixture: ...`), in one undo step; a second press takes the old ones out and
//! draws new ones. The design's own bodies are exported without the fixtures, so the rating, the
//! mass and the setup plan never count them (rated.rs leaves them out of the fingerprint too).
//! The rules are jaws.rs, tested natively; the commands are `machinability::jaws_script`.
//! Provenance: our own code against SolidCraft's plugin contract (wit/plugin.wit, world
//! `machinability`), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{files, ui};
use super::{bodies, invalid, run, status, stored};
use crate::options::{self, PANEL};
use crate::{STEP_FILE, WORK_GRANT, jaws};
use machinability::brep::Brep;
use machinability::jaws::{Sizes, is_drawn, parts};
use machinability::jaws_script::{self, Names};
use machinability_web::step::{DEFLECTION, MAX_TRIANGLES, read_capped};
use serde_json::{Value, json};

/// [`jaws::ENTRY`]: the whole run is one undo step — the old fixtures out, the new jaws drawn.
pub(super) fn show(params: &Value) -> Result<Value, PluginError> {
    let all = bodies()?;
    // Only the jaws the plugin drew: a fixture body of the user stays.
    let old: Vec<String> = all.iter().filter(|b| is_drawn(b)).cloned().collect();
    let parts = parts(&all);
    if parts.is_empty() {
        return Err(invalid(
            "bodies",
            super::super::text::t("error.jaws.noparts"),
        ));
    }
    let values = stored("settings")?.unwrap_or_else(|| json!({}));
    let s = options::settings(&values).map_err(|e| invalid("settings", e))?;
    let sizes = Sizes::load().map_err(|e| invalid("jaws", e))?;
    export(&all, &parts)?;
    let text = crate::step_from_bytes(files::read_file(WORK_GRANT, STEP_FILE)?);
    let brep: Brep = read_capped(&text, DEFLECTION, MAX_TRIANGLES)
        .map_err(|e| invalid("step", e.to_string()))?;
    let name = match parts.as_slice() {
        [one] => one.clone(),
        _ => super::super::text::t("report.design").to_string(),
    };
    let analysis = machinability::analyze(&name, &brep, &s).map_err(|e| invalid("analyze", e))?;
    let (setup, kind) = jaws::pick(&analysis, params).map_err(|e| invalid("jaws", e))?;
    let drawn =
        jaws::draw(&brep, setup, kind, &s, &sizes, &analysis).map_err(|e| invalid("jaws", e))?;
    let script = jaws_script::commands(&drawn, &sizes, &old);
    let mut names = Names::new();
    draw_script(&script, &mut names)?;
    let line = jaws::status(&drawn);
    status(&line)?;
    ui::show_panel(PANEL, true)?;
    Ok(jaws::reply(&drawn, &jaws::drawn(&drawn, &names), &line))
}

/// Exports the part to the work folder: the bodies `parts` of a design that also has fixtures in
/// `all`, else the whole design.
pub(super) fn export(all: &[String], parts: &[String]) -> Result<(), PluginError> {
    write(all, parts, STEP_FILE)
}

/// [`export`] to the file `file` of the work folder, and its text.
pub(super) fn export_to(
    all: &[String],
    parts: &[String],
    file: &str,
) -> Result<String, PluginError> {
    write(all, parts, file)?;
    Ok(crate::step_from_bytes(files::read_file(WORK_GRANT, file)?))
}

fn write(all: &[String], parts: &[String], file: &str) -> Result<(), PluginError> {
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
