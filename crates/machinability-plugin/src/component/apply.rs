//! Apply fix (CamCraftLabs#264, CamCraftLabs#310): the entries `fix`, `fix-row`, `fix-like` and
//! `fix-all`, all or none. Split from component.rs to keep each file short.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{control, files, log, ui, user_storage};
use super::{
    bodies, draw, fingerprint, invalid, keep, load, memory, remember, run, say, status, stored,
    token,
};
use crate::options::{self, PANEL};
use crate::saved::Button;
use machinability::fix::Pick;
use serde_json::{Value, json};

/// Which findings a fix entry takes.
pub(super) enum FixFrom {
    /// The `fix` dialog or a tool call: `finding`, `like` or all.
    Params,
    /// A panel button on the finding clicked last: that one, or its group.
    Row { like: bool },
    /// The panel button for every sharp inside corner.
    All,
}

/// The findings the row of the button's event takes (else the row clicked last: a finding, a
/// group or a rule, fix::row_pick), while the design still has the shape it was rated with
/// (CamCraftLabs#310: a row click or a new token alone never makes the rating stale). `None`
/// when the shape is no longer the rated one; `Button::Refuse` when the saved panel does not read.
fn clicked(params: &Value, like: bool) -> Result<Option<Button>, PluginError> {
    let last = stored("row")?.and_then(|v| v.as_str().map(String::from));
    let row = crate::rated::row(params, last)
        .ok_or_else(|| invalid("row", "click a sharp corner in the panel's findings first"))?;
    let now = token()?;
    let rated = crate::rated::of_design(stored("ratings")?.as_ref(), &now).unwrap_or(Value::Null);
    if !crate::rated::is_current(&rated, fingerprint().as_deref()) {
        return Ok(None);
    }
    // A panel file that does not read refuses the fix with "press Rate again" (saved.rs): the row
    // id alone could take a wider group (review of PR #354).
    let saved = load(&now);
    let saved = match &saved {
        Ok(s) => Ok(s.as_ref().map(|s| &s.model)),
        Err(text) => Err(text.as_str()),
    };
    crate::saved::button(&row, like, saved)
        .map(Some)
        .map_err(|e| invalid("row", e))
}

/// A fix that applies nothing: the panel says which corner stopped it and why, and the call
/// succeeds so that SolidCraft keeps the panel's status (a failed call drops its panel updates).
pub(super) fn refuse(reply: Value, text: &str) -> Result<Value, PluginError> {
    status(text)?;
    ui::show_panel(PANEL, true)?;
    say(log::Level::Warn, &format!("machinability: {text}"));
    Ok(reply)
}

pub(super) fn export(file: &str) -> Result<String, PluginError> {
    let path = format!("grant:{}/{file}", crate::WORK_GRANT);
    run("file.export_step", &json!({ "path": path }))?;
    Ok(crate::step_from_bytes(files::read_file(
        crate::WORK_GRANT,
        file,
    )?))
}

/// A fix that failed, and whether the fillet may already have changed the design: then the
/// call must fail, so that SolidCraft takes the whole call back (CamCraftLabs#315).
pub(super) struct FixFailed {
    pub(super) err: PluginError,
    pub(super) changed: bool,
}

impl From<PluginError> for FixFailed {
    fn from(err: PluginError) -> Self {
        FixFailed { err, changed: true }
    }
}

/// Everything a fix decides before it changes the design.
struct Prepared {
    s: machinability::Settings,
    /// The reply's `intent` and the design's intent (CamCraftLabs#395).
    used: Value,
    design: Option<crate::intent::Intent>,
    bodies: Vec<String>,
    plan: crate::fix::Plan,
}

/// What `prepare` found: a fix to apply, or a refusal already shown in the panel (the reply,
/// with `applied: false`; nothing was changed).
enum Ready {
    Apply(Box<Prepared>),
    Refused(Value),
}

fn prepare(params: &Value, from: &FixFrom) -> Result<Ready, PluginError> {
    let saved = stored("settings")?.unwrap_or_else(|| json!({}));
    let (s, used, design) = super::intent::settings(&options::merged(&saved, params))?;
    let pick = match from {
        FixFrom::Params => crate::fix::pick(params).map_err(|e| invalid("finding", e))?,
        FixFrom::Row { like } => match clicked(params, *like)? {
            // The rating is of another shape: nothing is changed, and the panel says so.
            None => {
                let reply = refuse(crate::rated::stale_refusal(), crate::rated::STALE_ROW)?;
                return Ok(Ready::Refused(reply));
            }
            Some(Button::Refuse(text)) => {
                let reply = json!({"applied": false, "corners": 0, "status": text});
                return Ok(Ready::Refused(refuse(reply, &text)?));
            }
            Some(Button::Take(pick)) => pick,
        },
        FixFrom::All => Pick::All,
    };
    let radius = match from {
        FixFrom::Params => crate::fix::radius(params, &s).map_err(|e| invalid("radius", e))?,
        _ => machinability::fix::default_radius(&s),
    };
    let bodies = bodies()?;
    if bodies.len() != 1 {
        return Err(PluginError::Unsupported(format!(
            "the fix takes a design with one body; this one has {}",
            bodies.len()
        )));
    }
    control::progress(0.1, "exporting the design to STEP");
    let before = export(crate::STEP_FILE)?;
    control::progress(0.25, "finding the corners");
    let plan = match crate::fix::plan(&before, &s, &pick, radius) {
        Ok(plan) => plan,
        // The chosen row has no automatic fix: the fix area shows its suggested changes. (A
        // dialog or tool call that names such a finding still fails with the reason.)
        Err(e) => {
            match crate::fix::no_fix_status(&e).filter(|_| matches!(from, FixFrom::Row { .. })) {
                Some(text) => {
                    let reply = json!({"applied": false, "corners": 0, "status": text});
                    return Ok(Ready::Refused(refuse(reply, &text)?));
                }
                None => return Err(PluginError::Unsupported(e)),
            }
        }
    };
    // All or none (CamCraftLabs#310): a corner whose walls are too narrow stops the whole fix
    // before anything is changed, and the panel names it.
    let blocked = crate::fix::room(&plan.brep, &plan.targets, plan.radius);
    if !blocked.is_empty() {
        let (reply, status) = crate::fix::refusal(&plan, &blocked, None);
        return Ok(Ready::Refused(refuse(reply, &status)?));
    }
    Ok(Ready::Apply(Box::new(Prepared {
        s,
        used,
        design,
        bodies,
        plan,
    })))
}

/// Apply fix (CamCraftLabs#264): rounds the chosen sharp inside corners with SolidCraft's own
/// `solid.fillet`, checks the changed design again and shows the new rating. Any error once the
/// fillet ran fails the call, and SolidCraft then rolls the whole call back: the design stays
/// as it was. A fix that passes is one undo step.
pub(super) fn fix(params: &Value, from: FixFrom) -> Result<Value, FixFailed> {
    let unchanged = |err| FixFailed {
        err,
        changed: false,
    };
    let Prepared {
        s,
        used,
        design,
        bodies,
        plan,
    } = match prepare(params, &from).map_err(unchanged)? {
        Ready::Apply(p) => *p,
        Ready::Refused(reply) => return Ok(reply),
    };
    control::progress(0.4, "rounding the corners");
    // One `solid.fillet` for all the corners: when SolidCraft refuses it, it changes nothing.
    match run("solid.fillet", &plan.fillet) {
        Ok(_) => {}
        Err(PluginError::CommandFailed(f)) => {
            let (reply, status) = crate::fix::refusal(&plan, &[], Some(&f.reason));
            return refuse(reply, &status).map_err(unchanged);
        }
        Err(e) => return Err(e.into()),
    }
    control::progress(0.55, "checking the changed design");
    let after = export(crate::fix::FIXED_FILE)?;
    let outcome = crate::fix::check(&plan, &after, &s).map_err(PluginError::Unsupported)?;
    control::progress(0.75, "rating the changed design");
    let model_faces: Vec<Value> = bodies
        .iter()
        .map(|b| run("model.faces", &json!({ "body": b })).unwrap_or(Value::Null))
        .collect();
    let mut rated = crate::rate_within(&after, &s, &bodies, &model_faces, Some(memory()))
        .map_err(PluginError::Unsupported)?;
    // The verdict of the design's requirement (CamCraftLabs#398) on the fixed design. Best
    // effort: the fix is made, and a failed read must not take it back.
    let requirement = super::requirement::current().unwrap_or_default();
    crate::requirement::add(&mut rated, requirement.as_deref());
    crate::intent::add(&mut rated, used, design.as_ref()); // under the score (#396)
    let text = crate::fix::status(&outcome);
    let now = token()?;
    let saved = crate::list::Saved {
        model: rated.model,
        view: Default::default(),
        chosen: None,
        status: text.clone(),
    };
    keep(&now, &saved)?;
    draw(&saved)?;
    super::shown(&now)?;
    user_storage::remove("row")?;
    // The panel now shows the rating of the fixed design, so it is stored with the fixed
    // design's shape; the token SolidCraft gives the design when it commits this call is not
    // known yet, so only the design is stored and `changed` compares the shape (rated.rs).
    remember(&crate::rated::design_only(&now), &text)?;
    let status = text;
    let mut reply = crate::fix::reply(&outcome);
    reply["sharp_corners_left"] = crate::fix::sharp_left(&rated.reply).into();
    reply["rating"] = rated.reply;
    say(log::Level::Info, &format!("machinability: {status}"));
    Ok(reply)
}
