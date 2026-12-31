//! The hole and radius fixes (CamCraftLabs#312), and the chamfer and widen-slot fixes
//! (CamCraftLabs#573): the tool entry `fix-finding` and the panel buttons `fix-<action>`. Each
//! fix is one SolidCraft command in this one call, so one Undo takes it back; the design is
//! checked after it, and any error from the command on fails the call,
//! so SolidCraft rolls it back. A fix that cannot be done here applies nothing and says why in
//! the panel. Split from component.rs to keep each file short.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::apply::{FixFailed, FixFrom, refuse, take_back};
use super::craft::plugin::types::PluginError;
use super::craft::plugin::{control, log, user_storage};
use super::read;
use super::relieve::{Of, relieve};
use super::{
    bodies, draw, fingerprint, invalid, keep, memory, remember, run, say, shown, stored, token,
};
use crate::fixmore::{self, Planned, Which};
use crate::options;
use crate::placed::Part;
use crate::text::{t, tf};
use machinability::chamferfix::{self, Bevel};
use machinability::holefix::{self, Action, Edit, Round};
use machinability::relief::Options;
use serde_json::{Value, json};

fn unchanged(err: PluginError) -> FixFailed {
    FixFailed {
        err,
        changed: false,
    }
}

/// The first finding of the row the button's event names (else the row clicked last: a finding,
/// a group or a rule), while the design still has the shape it was rated with; `None` when the
/// shape is no longer the rated one (as apply.rs `clicked`).
fn clicked(params: &Value) -> Result<Option<usize>, PluginError> {
    let last = stored("row")?.and_then(|v| v.as_str().map(String::from));
    let row =
        crate::rated::row(params, last).ok_or_else(|| invalid("row", t("error.click_finding")))?;
    let now = token()?;
    let rated = crate::rated::of_design(stored("ratings")?.as_ref(), &now).unwrap_or(Value::Null);
    if !crate::rated::is_current(&rated, fingerprint().as_deref()) {
        return Ok(None);
    }
    crate::fix::row_number(&row)
        .map(Some)
        .map_err(|e| invalid("row", e))
}

/// Applies nothing: the panel says why, and the call succeeds so that it keeps that status.
fn refused(act: Action, n: Option<usize>, why: &str) -> Result<Value, FixFailed> {
    let (reply, status) = fixmore::refusal(act, n, why);
    refuse(reply, &status).map_err(unchanged)
}

/// A feature's `made_by` and `timeline.inspect` replies, or why there are none.
type Made = Result<(Value, Value), String>;

/// The feature that made the first of `faces` that SolidCraft finds: the `made_by` of
/// `inspect.face_kernel_info` and that feature's `timeline.inspect`, or why there is none.
fn made_by(faces: &[usize], part: &Part, body: &str) -> Result<Made, PluginError> {
    let listed = run("model.faces", &json!({ "body": body }))?;
    let sc = crate::faces::parse_model_faces(0, &listed);
    let matched = crate::faces::match_part(part, &sc);
    let Some(face) = faces
        .iter()
        .find_map(|k| matched.get(*k).copied().flatten())
        .and_then(|j| sc.get(j))
    else {
        return Ok(Err(t("fillet.no_faces").into()));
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
    Ok(Ok((made_by, inspected)))
}

/// The `timeline.edit` of the Fillet feature that made radius `r`, or why there is none.
fn fillet_edit(r: &Round, part: &Part, body: &str) -> Result<Result<Edit, String>, PluginError> {
    Ok(
        made_by(&r.faces, part, body)?.and_then(|(made, inspected)| {
            fixmore::fillet_feature(&made, &inspected)
                .map(|(id, name)| holefix::round_edit(r, &id, &name))
        }),
    )
}

/// The `timeline.redefine` that makes the Fillet feature of round edge `b` a Chamfer feature of
/// the same edges (CamCraftLabs#573), or why it cannot.
fn chamfer_edit(b: &Bevel, part: &Part, body: &str) -> Result<Result<Edit, String>, PluginError> {
    Ok(
        made_by(&b.faces, part, body)?.and_then(|(made, inspected)| {
            let (id, name) = fixmore::fillet_feature(&made, &inspected)?;
            let params = fixmore::chamfer_params(&inspected, &name)?;
            Ok(chamferfix::bevel_edit(b, &id, &name, &params))
        }),
    )
}

/// A hole or radius fix: `from` is the action of a panel button (on the row clicked last), or
/// `None` for the tool entry (`action` with `finding` or `near`).
pub(super) fn fix_more(params: &Value, from: Option<Action>) -> Result<Value, FixFailed> {
    // One rule (CamCraftLabs#1597): a press that arrives while the panel's record is of another
    // design changes nothing and says "Press Check part first".
    if super::press_on_another_design(params)? {
        let line = t("step.press");
        let reply = json!({"applied": false, "corners": 0, "status": line});
        return refuse(reply, line).map_err(FixFailed::from);
    }
    // The two corner reliefs take every corner of the row (CamCraftLabs#1285).
    let act = match from {
        Some(a) => a,
        None => fixmore::action(params).map_err(|e| unchanged(invalid("action", e)))?,
    };
    if let Some(shape) = act.relief() {
        let of = match from {
            Some(_) => Of::Fix(FixFrom::Row { like: false }),
            None => {
                Of::Which(fixmore::which(params).map_err(|e| unchanged(invalid("finding", e)))?)
            }
        };
        let o = crate::relieve::options(params, Some(shape))
            .map_err(|(field, e)| unchanged(invalid(field, e)))?
            .unwrap_or_else(|| Options::new(shape));
        return relieve(params, of, o);
    }
    let (act, which) = match from {
        Some(a) => match clicked(params).map_err(unchanged)? {
            None => {
                let reply = refuse(crate::rated::stale_refusal(), t("error.stale_row"))
                    .map_err(unchanged)?;
                return Ok(reply);
            }
            Some(n) => (a, Which::Number(n)),
        },
        None => (
            act,
            fixmore::which(params).map_err(|e| unchanged(invalid("finding", e)))?,
        ),
    };
    let saved = stored("settings")
        .map_err(unchanged)?
        .unwrap_or_else(|| json!({}));
    // The design's machining intent over the saved settings (CamCraftLabs#395).
    let (s, used, design) =
        super::intent::settings(&options::merged(&saved, params)).map_err(unchanged)?;
    // The part's bodies only: a design with the jaws of Show jaws drawn is one body still
    // (CamCraftLabs#1250), and the export leaves the fixture bodies out too.
    let all = bodies().map_err(unchanged)?;
    let bodies = machinability::jaws::parts(&all);
    if bodies.len() != 1 {
        return Err(unchanged(PluginError::Unsupported(tf(
            "error.one_body",
            &[("n", &bodies.len())],
        ))));
    }
    control::progress(0.1, t("progress.exporting"));
    let part = read::to_fix(crate::STEP_FILE, &all, &bodies).map_err(unchanged)?;
    control::progress(0.25, t("progress.finding_place"));
    let brep = &part.brep;
    let before = machinability::analyze("design", brep, &s)
        .map_err(|e| unchanged(PluginError::Unsupported(e)))?;
    let n = match fixmore::number_in(&before, &part, &which, act.rules()) {
        Ok(n) => n,
        Err(why) => return refused(act, None, &why),
    };
    let edit = match fixmore::plan(brep, &before, n, act, &s) {
        Err(why) => return refused(act, Some(n), &why),
        Ok(Planned::Edit(e)) => *e,
        Ok(Planned::Round(r)) => match fillet_edit(&r, &part, &bodies[0]).map_err(unchanged)? {
            Ok(e) => e,
            Err(why) => return refused(act, Some(n), &why),
        },
        Ok(Planned::Bevel(b)) => match chamfer_edit(&b, &part, &bodies[0]).map_err(unchanged)? {
            Ok(e) => e,
            Err(why) => return refused(act, Some(n), &why),
        },
    };
    control::progress(0.4, act.title());
    for (i, c) in edit.commands.iter().enumerate() {
        let name = c["command"].as_str().unwrap_or_default();
        // On the part's body alone: a fixture that touches it stays whole (onbody.rs).
        let params = crate::onbody::on_body(name, &c["params"], &bodies[0]);
        let (name, params) = part.command(name, &params);
        match run(&name, &params) {
            Ok(reply) => {
                // An added feature that does not compute is no error of the command.
                if name == "timeline.add"
                    && let Some(why) = crate::partial::failed(&reply)
                {
                    take_back(&name, &reply)?;
                    return refused(act, Some(n), &why);
                }
                if let Some(why) = fixmore::failing(&reply) {
                    return Err(PluginError::Unsupported(why).into());
                }
            }
            // SolidCraft refused the first command: nothing was changed.
            Err(PluginError::CommandFailed(f)) if i == 0 => {
                let why = tf(
                    "fix.command_said",
                    &[("command", &f.command), ("reason", &f.reason)],
                );
                return refused(act, Some(n), &why);
            }
            Err(e) => return Err(e.into()),
        }
    }
    control::progress(0.55, t("progress.checking_again"));
    let after = read::fixed(&all, &bodies)?;
    let outcome = fixmore::check_part(&edit, brep, &before, &after.brep, &s)
        .map_err(PluginError::Unsupported)?;
    drop((part, before));
    control::progress(0.75, t("progress.rating_again"));
    let model_faces: Vec<Value> = bodies
        .iter()
        .map(|b| run("model.faces", &json!({ "body": b })).unwrap_or(Value::Null))
        .collect();
    let mut rated = crate::rate_part(after, &s, &bodies, &model_faces, Some(memory()))
        .map_err(PluginError::Unsupported)?;
    // As the corner fix (apply.rs): the requirement's verdict, best effort.
    crate::requirement::add_read(&mut rated, super::requirement::current());
    crate::intent::add(&mut rated, used, design.as_ref()); // under the score (#396)
    let status = fixmore::status(&edit, &outcome);
    let now = token()?;
    super::tapped::keep_after_fix(&now, &rated.analysis); // what Confirm threads confirms (#616)
    let line = super::step::after_fix(&now, &mut rated.model, &status, !outcome.new.is_empty());
    let saved = crate::list::Saved::new(rated.model, line.clone());
    super::step::select(&saved.model, false);
    keep(&now, &saved)?;
    draw(&saved)?;
    shown(&now)?;
    user_storage::remove("row")?;
    // As the corner fix (apply.rs): the rating of the fixed shape, with the design only.
    remember(&crate::rated::design_only(&now), &saved, &line)?;
    let mut reply = fixmore::reply(&edit, &outcome);
    reply["rating"] = rated.reply;
    say(log::Level::Info, &format!("machinability: {status}"));
    Ok(reply)
}
