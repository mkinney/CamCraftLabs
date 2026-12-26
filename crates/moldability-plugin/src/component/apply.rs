//! The entries `fix-draft` and `fix-corners` (CamCraftLabs#565). SolidCraft makes one plugin call
//! one undo step and rolls the whole call back when it fails (its `docs/plugins.md`). A fix that
//! the check after does not accept is deleted again and the call succeeds, so the panel can say
//! why; an error that leaves the design changed fails the call.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{control, log, ui};
use super::{
    Last, checked, draw, export, fingerprint, hinge_marks, invalid, keep, limits, parts, run, say,
    settings_for, status, status_after_fix, token, with_pick,
};
use crate::fix::{self, Kind};
use crate::options::PANEL;
use crate::text::{t, tf};
use serde_json::{Value, json};

/// A fix that changes nothing: the panel says why.
pub(super) fn refuse(why: &str) -> Result<Value, PluginError> {
    let text = tf("fix.nothing", &[("why", &why)]);
    status(&text)?;
    ui::show_panel(PANEL, true)?;
    say(log::Level::Warn, &format!("moldability: {text}"));
    Ok(crate::reply::refused(&text))
}

/// Deletes the features this call made, the last first. A reply without a feature fails the
/// call, so SolidCraft takes everything back.
pub(super) fn take_back(made: &[Value]) -> Result<(), PluginError> {
    for reply in made.iter().rev() {
        let id = reply
            .get("feature")
            .filter(|id| !id.is_null())
            .ok_or_else(|| invalid("timeline.delete", t("error.no_feature")))?;
        run("timeline.delete", &json!({ "features": [id] }))?;
    }
    Ok(())
}

pub(super) fn fix(params: &Value, kind: Kind) -> Result<Value, PluginError> {
    let s = settings_for(&with_pick(params)?)?;
    let marks = hinge_marks(params)?;
    let finding = fix::finding_param(params).map_err(|e| invalid("finding", e))?;
    let bodies = parts()?;
    if bodies.len() != 1 {
        return refuse(&tf("fix.one_body", &[("n", &bodies.len())]));
    }
    control::progress(0.1, t("progress.checking"));
    let text = export()?;
    // The second check uses the memory of the first again: WebAssembly memory never shrinks, so
    // asked again it would look used up.
    let memory = limits::memory();
    let before = checked(&text, &s, &marks, &bodies, memory)?.check;
    let brep = machinability_web::step::read(&text).map_err(PluginError::Unsupported)?;
    let plan = match fix::plan(&before, &brep, kind, finding) {
        Ok(plan) => plan,
        Err(why) => return refuse(&why),
    };
    drop((brep, text));
    control::progress(0.4, t("progress.changing"));
    let mut made = Vec::new();
    for (command, args) in &plan.commands {
        // On the part's body alone, as its test: a fixture body may share the corner's edge or a
        // face with the part (machinability_plugin::onbody, CamCraftLabs#1305).
        let params = machinability_plugin::onbody::on_body(command, args, &bodies[0]);
        match run(command, &params) {
            Ok(reply) => made.push(reply),
            Err(PluginError::CommandFailed(c)) => {
                take_back(&made)?;
                return refuse(&tf("fix.failed", &[("reason", &c.reason)]));
            }
            Err(e) => return Err(e),
        }
    }
    control::progress(0.6, t("progress.checking_again"));
    let after = export().and_then(|text| checked(&text, &s, &marks, &bodies, memory));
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
        return refuse(&tf("fix.after", &[("why", &why)]));
    }
    let text = fix::status(&plan);
    draw(after.cells)?;
    status_after_fix(&text)?;
    // The panel now shows the check of the changed design: the listener must not call it stale.
    keep(Last::new(&token()?, fingerprint(), &text))?;
    say(log::Level::Info, &format!("moldability: {text}"));
    Ok(crate::reply::fixed(
        &plan,
        fix::left(&after.check, kind),
        &text,
        after.reply,
    ))
}
