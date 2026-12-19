//! The entries `fix-draft` and `fix-corners` (CamCraftLabs#565). SolidCraft makes one plugin call
//! one undo step and rolls the whole call back when it fails (its `docs/plugins.md`). A fix that
//! the check after does not accept is deleted again and the call succeeds, so the panel can say
//! why; an error that leaves the design changed fails the call.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{control, log, ui};
use super::{
    Last, bodies, checked, draw, export, fingerprint, hinge_marks, invalid, keep, run, say,
    settings_for, status, status_after_fix, token, with_pick,
};
use crate::fix::{self, Kind};
use crate::options::PANEL;
use serde_json::{Value, json};

/// A fix that changes nothing: the panel says why.
pub(super) fn refuse(why: &str) -> Result<Value, PluginError> {
    let text = format!("Nothing was changed. {why}");
    status(&text)?;
    ui::show_panel(PANEL, true)?;
    say(log::Level::Warn, &format!("moldability: {text}"));
    Ok(json!({"applied": false, "status": text}))
}

/// Deletes the features this call made, the last first. A reply without a feature fails the
/// call, so SolidCraft takes everything back.
pub(super) fn take_back(made: &[Value]) -> Result<(), PluginError> {
    for reply in made.iter().rev() {
        let id = reply
            .get("feature")
            .filter(|id| !id.is_null())
            .ok_or_else(|| invalid("timeline.delete", "a command's reply names no feature"))?;
        run("timeline.delete", &json!({ "features": [id] }))?;
    }
    Ok(())
}

pub(super) fn fix(params: &Value, kind: Kind) -> Result<Value, PluginError> {
    let s = settings_for(&with_pick(params)?)?;
    let marks = hinge_marks(params)?;
    let finding = fix::finding_param(params).map_err(|e| invalid("finding", e))?;
    let bodies = bodies()?;
    if bodies.len() != 1 {
        return refuse(&format!(
            "The fix takes a design with one body; this one has {}.",
            bodies.len()
        ));
    }
    control::progress(0.1, "checking the part");
    let text = export()?;
    let before = checked(&text, &s, &marks, &bodies)?.check;
    let brep = machinability_web::step::read(&text).map_err(PluginError::Unsupported)?;
    let plan = match fix::plan(&before, &brep, kind, finding) {
        Ok(plan) => plan,
        Err(why) => return refuse(&why),
    };
    drop((brep, text));
    control::progress(0.4, "changing the design");
    let mut made = Vec::new();
    for (command, args) in &plan.commands {
        match run(command, args) {
            Ok(reply) => made.push(reply),
            Err(PluginError::CommandFailed(c)) => {
                take_back(&made)?;
                return refuse(&format!("SolidCraft could not do it: {}", c.reason));
            }
            Err(e) => return Err(e),
        }
    }
    control::progress(0.6, "checking the changed design");
    let after = export().and_then(|text| checked(&text, &s, &marks, &bodies));
    let after = match after {
        Ok(after) => after,
        Err(e @ PluginError::Cancelled) => return Err(e),
        Err(e) => {
            take_back(&made)?;
            return Err(e);
        }
    };
    if let Err(why) = fix::judge(&before, &after.check, &plan) {
        take_back(&made)?;
        return refuse(&format!("After the change, {why}."));
    }
    let text = fix::status(&plan);
    draw(after.cells)?;
    status_after_fix(&text)?;
    // The panel now shows the check of the changed design: the listener must not call it stale.
    keep(Last::new(&token()?, fingerprint(), &text))?;
    say(log::Level::Info, &format!("moldability: {text}"));
    Ok(json!({
        "applied": true,
        "findings_fixed": plan.targets,
        "findings_skipped": plan.skipped,
        "radius": plan.radius,
        "outside_radii": plan.outside,
        "left_of_this_kind": fix::left(&after.check, kind),
        "status": text,
        "check": after.reply,
    }))
}
