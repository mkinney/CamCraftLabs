//! The hole and radius fixes (CamCraftLabs#312): the tool entry `fix-finding` and the panel
//! buttons `fix-<action>`. Each fix is one SolidCraft command in this one call, so one Undo takes
//! it back; the design is checked after it, and any error from the command on fails the call,
//! so SolidCraft rolls it back. A fix that cannot be done here applies nothing and says why in
//! the panel. Split from component.rs to keep each file short.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::apply::{FixFailed, clicked, export, refuse};
use super::craft::plugin::types::PluginError;
use super::craft::plugin::{control, log, ui, user_storage};
use super::{bodies, invalid, memory, remember, remember_hints, report, run, say, stored, to_wit};
use crate::fixmore::{self, Planned, Which};
use crate::options::{self, PANEL};
use machinability::brep::Brep;
use machinability::holefix::{self, Action, Edit, Round};
use serde_json::{Value, json};

fn unchanged(err: PluginError) -> FixFailed {
    FixFailed {
        err,
        changed: false,
    }
}

/// Applies nothing: the panel says why, and the call succeeds so that it keeps that status.
fn refused(act: Action, n: Option<usize>, why: &str) -> Result<Value, FixFailed> {
    let (reply, status) = fixmore::refusal(act, n, why);
    refuse(reply, &status).map_err(unchanged)
}

/// The `timeline.edit` of the Fillet feature that made radius `r`, or why there is none.
fn fillet_edit(r: &Round, brep: &Brep, body: &str) -> Result<Result<Edit, String>, PluginError> {
    let faces = run("model.faces", &json!({ "body": body }))?;
    let sc = crate::faces::parse_model_faces(0, &faces);
    let matched = crate::faces::match_faces(brep, &sc);
    let Some(face) = r
        .faces
        .iter()
        .find_map(|k| matched.get(*k).copied().flatten())
        .and_then(|j| sc.get(j))
    else {
        return Ok(Err("SolidCraft found none of the radius's faces".into()));
    };
    let info = run(
        "inspect.face_kernel_info",
        &json!({"body": body, "face": face.index}),
    )?;
    let made_by = info.get("made_by").cloned().unwrap_or(Value::Null);
    let inspected = match made_by.get("id").filter(|v| !v.is_null()) {
        Some(id) => run("timeline.inspect", &json!({ "feature": id }))?,
        None => Value::Null,
    };
    Ok(fixmore::fillet_feature(&made_by, &inspected)
        .map(|(id, name)| holefix::round_edit(r, &id, &name)))
}

/// A hole or radius fix: `from` is the action of a panel button (on the row clicked last), or
/// `None` for the tool entry (`action` with `finding` or `near`).
pub(super) fn fix_more(params: &Value, from: Option<Action>) -> Result<Value, FixFailed> {
    let (act, which) = match from {
        Some(a) => match clicked(params, "a finding").map_err(unchanged)? {
            None => {
                let reply = refuse(crate::rated::stale_refusal(), crate::rated::STALE_ROW)
                    .map_err(unchanged)?;
                return Ok(reply);
            }
            Some(n) => (a, Which::Number(n)),
        },
        None => (
            fixmore::action(params).map_err(|e| unchanged(invalid("action", e)))?,
            fixmore::which(params).map_err(|e| unchanged(invalid("finding", e)))?,
        ),
    };
    let saved = stored("settings")
        .map_err(unchanged)?
        .unwrap_or_else(|| json!({}));
    let s = options::settings(&options::merged(&saved, params))
        .map_err(|e| unchanged(invalid("params", e)))?;
    let bodies = bodies().map_err(unchanged)?;
    if bodies.len() != 1 {
        return Err(unchanged(PluginError::Unsupported(format!(
            "the fix takes a design with one body; this one has {}",
            bodies.len()
        ))));
    }
    control::progress(0.1, "exporting the design to STEP");
    let text = export(crate::STEP_FILE).map_err(unchanged)?;
    control::progress(0.25, "finding the hole or radius");
    let brep =
        machinability_web::step::read(&text).map_err(|e| unchanged(PluginError::Unsupported(e)))?;
    drop(text);
    let before = machinability::analyze("design", &brep, &s)
        .map_err(|e| unchanged(PluginError::Unsupported(e)))?;
    let n = match fixmore::number(&before, &brep, &which, act.rules()) {
        Ok(n) => n,
        Err(why) => return refused(act, None, &why),
    };
    let edit = match fixmore::plan(&brep, &before, n, act, &s) {
        Err(why) => return refused(act, Some(n), &why),
        Ok(Planned::Edit(e)) => *e,
        Ok(Planned::Round(r)) => match fillet_edit(&r, &brep, &bodies[0]).map_err(unchanged)? {
            Ok(e) => e,
            Err(why) => return refused(act, Some(n), &why),
        },
    };
    control::progress(0.4, act.title());
    for (i, c) in edit.commands.iter().enumerate() {
        let name = c["command"].as_str().unwrap_or_default();
        match run(name, &c["params"]) {
            Ok(reply) => {
                if let Some(why) = fixmore::failing(&reply) {
                    return Err(PluginError::Unsupported(why).into());
                }
            }
            // SolidCraft refused the first command: nothing was changed.
            Err(PluginError::CommandFailed(f)) if i == 0 => {
                let why = format!("SolidCraft's {} said: {}", f.command, f.reason);
                return refused(act, Some(n), &why);
            }
            Err(e) => return Err(e.into()),
        }
    }
    control::progress(0.55, "checking the changed design");
    let after = export(crate::fix::FIXED_FILE)?;
    let outcome =
        fixmore::check(&edit, &brep, &before, &after, &s).map_err(PluginError::Unsupported)?;
    drop((brep, before));
    control::progress(0.75, "rating the changed design");
    let model_faces: Vec<Value> = bodies
        .iter()
        .map(|b| run("model.faces", &json!({ "body": b })).unwrap_or(Value::Null))
        .collect();
    let rated = crate::rate_within(&after, &s, &bodies, &model_faces, Some(memory()))
        .map_err(PluginError::Unsupported)?;
    let status = fixmore::status(&edit, &outcome);
    ui::clear_data(PANEL)?;
    ui::set_data(PANEL, &to_wit(rated.cells))?;
    ui::set_data(PANEL, &to_wit(report::status(&status)))?;
    ui::show_panel(PANEL, true)?;
    user_storage::remove("row")?;
    // As the corner fix (apply.rs): the rating of the fixed shape, with no token yet.
    remember(&Value::Null, &status)?;
    remember_hints(&rated.hints)?;
    let mut reply = fixmore::reply(&edit, &outcome);
    reply["rating"] = rated.reply;
    say(log::Level::Info, &format!("machinability: {status}"));
    Ok(reply)
}
