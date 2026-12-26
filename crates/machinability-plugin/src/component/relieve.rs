//! Corner relief (CamCraftLabs#1285): `fix` with a `shape`, `fix-finding` with a relief action, and
//! the panel buttons `fix-relieve-diagonal` and `fix-relieve-side`. The cuts are one call, so one
//! Undo takes them back. When the check after them fails, they are deleted again, so that the panel
//! can say why; any other error after the first cut fails the call, and SolidCraft rolls it back.
//! Unlike the round, this fix takes a design with several bodies: a key may stand in its pocket.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::apply::{FixFailed, FixFrom, export, model_faces, refuse, row_pick, show_fixed};
use super::craft::plugin::control;
use super::craft::plugin::types::PluginError;
use super::{bodies, invalid, memory, run, stored};
use crate::fixmore::{self, Which};
use crate::relieve as rules;
use crate::text::t;
use crate::{STEP_FILE, options};
use machinability::fix::{Pick, SHARP_CORNER};
use machinability::relief::{self, Options};
use serde_json::{Value, json};

/// The corners a call takes: as a corner fix does, or the one finding of `fix-finding`.
pub(super) enum Of {
    Fix(FixFrom),
    Which(Which),
}

fn unchanged(err: PluginError) -> FixFailed {
    FixFailed {
        err,
        changed: false,
    }
}

/// Deletes the cuts this run made.
fn take_back(made: &[Value]) -> Result<(), PluginError> {
    if made.is_empty() {
        return Ok(());
    }
    run("timeline.delete", &json!({ "features": made })).map(|_| ())
}

pub(super) fn relieve(params: &Value, of: Of, o: Options) -> Result<Value, FixFailed> {
    let saved = stored("settings")
        .map_err(unchanged)?
        .unwrap_or_else(|| json!({}));
    let (s, used, design) =
        super::intent::settings(&options::merged(&saved, params)).map_err(unchanged)?;
    let pick = match &of {
        Of::Fix(FixFrom::Params) => {
            Some(crate::fix::pick(params).map_err(|e| unchanged(invalid("finding", e)))?)
        }
        Of::Fix(FixFrom::Row { like }) => match row_pick(params, *like).map_err(unchanged)? {
            Ok(pick) => Some(pick),
            Err(refused) => return Ok(refused),
        },
        Of::Fix(FixFrom::All) => Some(Pick::All),
        Of::Which(_) => None,
    };
    let all = bodies().map_err(unchanged)?;
    // The jaws and other fixtures (CamCraftLabs#1085) are not the part.
    let parts = machinability::jaws::parts(&all);
    if parts.is_empty() {
        let why = PluginError::Unsupported(t("error.no_body").into());
        return Err(unchanged(why));
    }
    control::progress(0.1, t("progress.exporting"));
    let text = export(STEP_FILE, &all, &parts).map_err(unchanged)?;
    control::progress(0.25, t("progress.finding_corners"));
    let unsupported = |e: String| unchanged(PluginError::Unsupported(e));
    let start = rules::start(&text, &s, &model_faces(&parts)).map_err(unsupported)?;
    drop(text);
    let nothing = |status: String| {
        let reply = json!({"applied": false, "corners": 0, "status": status});
        refuse(reply, &status).map_err(unchanged)
    };
    let pick = match (pick, &of) {
        (Some(pick), _) => pick,
        (None, Of::Which(w)) => {
            match fixmore::number(&start.before, &start.brep, w, &[SHARP_CORNER]) {
                Ok(n) => Pick::Numbers(vec![n]),
                Err(why) => return nothing(why),
            }
        }
        (None, Of::Fix(_)) => Pick::All,
    };
    let mut plan = match relief::plan(&start.brep, &start.before, &pick, &o, &start.s) {
        Ok(plan) => plan,
        // The chosen row has another rule: the panel says so, as for the round (apply.rs).
        Err(e) => match crate::fix::no_fix_status(&e)
            .filter(|_| matches!(of, Of::Fix(FixFrom::Row { .. })))
        {
            Some(status) => return nothing(status),
            None => return Err(unsupported(e)),
        },
    };
    rules::cap(&mut plan);
    if plan.reliefs.is_empty() {
        let (reply, status) = rules::refusal(&plan.left, o.shape);
        return refuse(reply, &status).map_err(unchanged);
    }
    // With several bodies each cut names its own, so that a key in the pocket stays whole.
    let measured = match all.len() {
        1 => None,
        _ => Some(run("inspect.measure", &json!({})).map_err(unchanged)?),
    };
    let commands =
        relief::commands(&start.brep, &plan.reliefs, measured.as_ref()).map_err(unsupported)?;
    control::progress(0.4, t("progress.relieving"));
    let mut made = Vec::new();
    for c in &commands {
        let name = c["command"].as_str().unwrap_or_default();
        let reply = run(name, &c["params"])?;
        made.extend(reply.get("feature").filter(|id| !id.is_null()).cloned());
        if let Some(why) = crate::partial::failed(&reply) {
            take_back(&made)?;
            return Err(unsupported(why));
        }
    }
    control::progress(0.55, t("progress.checking_again"));
    let after = export(crate::fix::FIXED_FILE, &all, &parts)?;
    let outcome = match rules::check(&start, &plan.reliefs, &after) {
        Ok(outcome) => outcome,
        Err(why) => {
            take_back(&made)?;
            return Err(unsupported(why));
        }
    };
    drop(start);
    control::progress(0.75, t("progress.rating_again"));
    let rated = crate::rate_within(&after, &s, &parts, &model_faces(&parts), Some(memory()))
        .map_err(PluginError::Unsupported)?;
    let reply = rules::reply(&outcome, &plan, o.shape);
    let status = rules::status(&outcome, &plan);
    let more = !plan.left.is_empty() || !outcome.new.is_empty();
    Ok(show_fixed(
        rated,
        used,
        design.as_ref(),
        reply,
        (&status, more),
    )?)
}
