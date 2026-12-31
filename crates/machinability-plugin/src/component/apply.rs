//! Apply fix (CamCraftLabs#264, CamCraftLabs#310): the entries `fix`, `fix-row`, `fix-like` and
//! `fix-all`; they round what fits and name the rest (CamCraftLabs#461). Split from component.rs to keep each file short.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{control, log, ui_v2 as ui, user_storage};
use super::read;
use super::relieve::{Of, relieve};
use super::{
    bodies, draw, fingerprint, invalid, keep, load, memory, remember, run, say, status, stored,
    token,
};
use crate::options::{self, PANEL};
use crate::placed::Part;
use crate::saved::Button;
use crate::text::{t, tf};
use machinability::fix::{Outcome, Pick, Target};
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
    let row =
        crate::rated::row(params, last).ok_or_else(|| invalid("row", t("error.click_corner")))?;
    let now = token()?;
    let rated = crate::rated::of_design(stored("ratings")?.as_ref(), &now).unwrap_or(Value::Null);
    if !crate::rated::is_current(&rated, fingerprint().as_deref()) {
        return Ok(None);
    }
    // A panel file that does not read refuses the fix with "press Check part" (saved.rs): the row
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

/// The findings a panel button takes ([`clicked`]), or the reply of a refusal that the panel
/// already shows.
pub(super) fn row_pick(params: &Value, like: bool) -> Result<Result<Pick, Value>, PluginError> {
    Ok(match clicked(params, like)? {
        Some(Button::Take(pick)) => Ok(pick),
        // The rating is of another shape: nothing is changed, and the panel says so.
        None => Err(refuse(crate::rated::stale_refusal(), t("error.stale_row"))?),
        Some(Button::Refuse(text)) => {
            let reply = json!({"applied": false, "corners": 0, "status": text});
            Err(refuse(reply, &text)?)
        }
    })
}

/// The `model.faces` replies of `bodies`; best effort, as in a rating.
pub(super) fn model_faces(bodies: &[String]) -> Vec<Value> {
    bodies
        .iter()
        .take(crate::MAX_NAMED_BODIES)
        .map(|b| run("model.faces", &json!({ "body": b })).unwrap_or(Value::Null))
        .collect()
}

/// A fix that applies nothing: the panel says why, and the call succeeds so that SolidCraft keeps the panel's status (a failed call drops its panel updates).
pub(super) fn refuse(reply: Value, text: &str) -> Result<Value, PluginError> {
    status(text)?;
    ui::show_panel(PANEL, true)?;
    say(log::Level::Info, &format!("machinability: {text}"));
    Ok(reply)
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
    /// Every body of the design, the fixture bodies of Show jaws included (CamCraftLabs#1250).
    all: Vec<String>,
    /// The part's bodies only, `machinability::jaws::parts(&all)`.
    bodies: Vec<String>,
    /// Where the part stands (CamCraftLabs#1446); its shape is in the plan.
    part: Part,
    /// The fix of the corners that fit.
    plan: crate::fix::Plan,
    /// The chosen corners the fix leaves as they are, and why.
    left: Vec<crate::room::Blocked>,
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
        FixFrom::Row { like } => match row_pick(params, *like)? {
            Ok(pick) => pick,
            Err(reply) => return Ok(Ready::Refused(reply)),
        },
        FixFrom::All => Pick::All,
    };
    let radius = match from {
        FixFrom::Params => crate::fix::radius(params, &s).map_err(|e| invalid("radius", e))?,
        _ => machinability::fix::default_radius(&s),
    };
    // The part's bodies only: a design with the jaws of Show jaws drawn is one body still
    // (CamCraftLabs#1250), and the export leaves the fixture bodies out too.
    let all = bodies()?;
    let bodies = machinability::jaws::parts(&all);
    if bodies.len() != 1 {
        return Err(PluginError::Unsupported(tf(
            "error.one_body",
            &[("n", &bodies.len())],
        )));
    }
    control::progress(0.1, t("progress.exporting"));
    let mut part = read::to_fix(crate::STEP_FILE, &all, &bodies)?;
    control::progress(0.25, t("progress.finding_corners"));
    let mut plan = match crate::fix::plan_part(part.take(), &s, &pick, radius) {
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
    // The corners whose walls are too narrow are left as they are (CamCraftLabs#461); when none
    // fits, nothing is changed and the panel says why.
    let mut left = crate::fix::room(&plan.brep, &plan.targets, plan.radius);
    plan.targets
        .retain(|t| !left.iter().any(|b| b.number == t.number));
    if plan.targets.is_empty() {
        show_where(&mut left, &part);
        let (reply, status) = crate::fix::refusal(plan.radius, &left);
        return Ok(Ready::Refused(refuse(reply, &status)?));
    }
    Ok(Ready::Apply(Box::new(Prepared {
        s,
        used,
        design,
        all,
        bodies,
        part,
        plan,
        left,
    })))
}

/// The corners `left` with their points where the part stands in the design.
fn show_where(left: &mut [crate::room::Blocked], part: &Part) {
    for b in left {
        b.at = part.out(None, b.at);
    }
}

/// Deletes the feature this run made, named by the reply of the command that made it, so the
/// design is as it was before it.
pub(super) fn take_back(command: &str, reply: &Value) -> Result<(), PluginError> {
    let id = reply
        .get("feature")
        .filter(|id| !id.is_null())
        .ok_or_else(|| invalid(command, t("error.no_feature")))?;
    run("timeline.delete", &json!({ "features": [id] })).map(|_| ())
}

/// Tests one fillet of exactly `set` on the part `body` and takes it back: `None` when SolidCraft
/// builds it, else its reason (partial.rs).
fn attempt(set: &[Target], radius: f64, p: &Prepared) -> Result<Option<String>, PluginError> {
    let test = crate::partial::test_feature(set, radius, &p.bodies[0]);
    let reply = run("timeline.add", &test)?;
    take_back("timeline.add", &reply)?;
    Ok(crate::partial::failed(&reply))
}

/// Checks the design SolidCraft changed and rates it; nothing is kept or shown yet.
fn checked(p: &Prepared) -> Result<(Outcome, crate::Rated), PluginError> {
    control::progress(0.55, t("progress.checking_again"));
    let after = read::fixed(&p.all, &p.bodies)?;
    let outcome =
        crate::fix::check_part(&p.plan, &after.brep, &p.s).map_err(PluginError::Unsupported)?;
    control::progress(0.75, t("progress.rating_again"));
    let faces = model_faces(&p.bodies);
    let rated = crate::rate_part(after, &p.s, &p.bodies, &faces, Some(memory()))
        .map_err(PluginError::Unsupported)?;
    Ok((outcome, rated))
}

/// Apply fix (CamCraftLabs#264): rounds the chosen sharp inside corners with SolidCraft's own
/// `solid.fillet`, checks the changed design again and shows the new rating. The corners that
/// cannot be rounded are left and named (CamCraftLabs#461). When the check fails, the fillet is
/// deleted again, so the panel can say why (SolidCraft drops the panel updates of a call that
/// fails). Any error after that fails the call, and SolidCraft rolls the whole call back. A fix
/// that passes is one fillet and one undo step.
pub(super) fn fix(params: &Value, from: FixFrom) -> Result<Value, FixFailed> {
    let unchanged = |err| FixFailed {
        err,
        changed: false,
    };
    if super::press_on_another_design(params)? {
        // One rule (CamCraftLabs#1597): a press that arrives while the panel's record is of
        // another design changes nothing and says "Press Check part first".
        let line = t("step.press");
        let reply = json!({"applied": false, "corners": 0, "status": line});
        return refuse(reply, line).map_err(FixFailed::from);
    }
    if matches!(from, FixFrom::All) && super::press_without_check(params)? {
        // **Fix all corners** acts on the check's findings and does not check the design again:
        // without a current check it changes nothing (CamCraftLabs#1597).
        let line = t("step.press");
        let reply = json!({"applied": false, "corners": 0, "status": line});
        return refuse(reply, line).map_err(FixFailed::from);
    }
    // A shape other than the round is a corner relief (CamCraftLabs#1285).
    let shape = match from {
        FixFrom::Params => crate::relieve::options(params, None),
        _ => Ok(None),
    };
    if let Some(o) = shape.map_err(|(field, e)| unchanged(invalid(field, e)))? {
        return relieve(params, Of::Fix(from), o);
    }
    let mut p = match prepare(params, &from).map_err(unchanged)? {
        Ready::Apply(p) => *p,
        Ready::Refused(reply) => return Ok(reply),
    };
    control::progress(0.35, t("progress.testing"));
    let radius = p.plan.radius;
    let (rounded, refused) = crate::partial::most(&p.plan.targets, crate::partial::TRIES, |set| {
        attempt(set, radius, &p)
    })?;
    p.left.extend(refused);
    p.left.sort_by_key(|b| b.number);
    show_where(&mut p.left, &p.part);
    if rounded.is_empty() {
        let (reply, status) = crate::fix::refusal(radius, &p.left);
        return refuse(reply, &status).map_err(unchanged);
    }
    p.plan.targets = rounded;
    control::progress(0.45, t("progress.rounding"));
    // On the part's body alone, as its test: a fixture may share the corner's edge (onbody.rs).
    let (targets, body) = (&p.plan.targets, &p.bodies[0]);
    let made = if p.part.moved {
        let made = run(
            "timeline.add",
            &crate::partial::feature(targets, radius, body),
        )?;
        if let Some(why) = crate::partial::failed(&made) {
            take_back("timeline.add", &made)?;
            return Err(unchanged(PluginError::Unsupported(why)));
        }
        made
    } else {
        run("solid.fillet", &crate::fix::fillet(targets, radius, body))?
    };
    let (outcome, rated) = match checked(&p) {
        Ok(done) => done,
        Err(e @ PluginError::Cancelled) => return Err(e.into()),
        Err(e) => {
            take_back("solid.fillet", &made)?;
            return Err(unchanged(e));
        }
    };
    let Prepared {
        used, design, left, ..
    } = p;
    let text = crate::partial::status(&outcome, &left);
    let reply = crate::partial::reply(&outcome, &left);
    let more = !left.is_empty() || !outcome.new.is_empty();
    Ok(show_fixed(
        rated,
        used,
        design.as_ref(),
        reply,
        (&text, more),
    )?)
}

/// Keeps and shows the rating of the fixed design with the status `text` (and whether the fix left
/// corners or made a new finding, step.rs `after_fix`), and completes the fix's `reply` with it.
pub(super) fn show_fixed(
    mut rated: crate::Rated,
    used: Value,
    design: Option<&crate::intent::Intent>,
    mut reply: Value,
    (text, more): (&str, bool),
) -> Result<Value, PluginError> {
    // The verdict of the design's requirement (CamCraftLabs#398) on the fixed design. Best
    // effort: the fix is made, and a failed read must not take it back.
    crate::requirement::add_read(&mut rated, super::requirement::current());
    crate::intent::add(&mut rated, used, design); // under the score (#396)
    let now = token()?;
    super::tapped::keep_after_fix(&now, &rated.analysis); // what Confirm threads confirms (#616)
    let line = super::step::after_fix(&now, &mut rated.model, text, more);
    let saved = crate::list::Saved::new(rated.model, line.clone());
    super::step::select(&saved.model, false);
    keep(&now, &saved)?;
    draw(&saved)?;
    super::shown(&now)?;
    user_storage::remove("row")?;
    // The panel now shows the rating of the fixed design, so it is stored with the fixed
    // design's shape; the token SolidCraft gives the design when it commits this call is not
    // known yet, so only the design is stored and `changed` compares the shape (rated.rs).
    remember(&crate::rated::design_only(&now), &saved, &line)?;
    reply["sharp_corners_left"] = crate::fix::sharp_left(&rated.reply).into();
    reply["rating"] = rated.reply;
    say(log::Level::Info, &format!("machinability: {text}"));
    Ok(reply)
}
