//! The entry `make-mold` (CamCraftLabs#576): plans the mold of the open design (make_mold.rs),
//! draws the part check with the mold's findings in the panel, and runs the commands of the
//! plan. SolidCraft makes one plugin call one undo step. A mold that cannot be planned or does
//! not fit is refused with the reason and nothing is changed; a command that fails takes back
//! what the call made.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::apply::{Tab, refuse_in, take_back};
use super::craft::plugin::types::PluginError;
use super::craft::plugin::{control, log};
use super::drawn::{draw_kept, keep, last_check, status, take_off, write_kept};
use super::quiet::{self, ui};
use super::{
    export, fingerprint, hinge_marks, language, limits, model_faces, no_place, parts, run, say,
    settings_for, token, values_for, with_pick,
};
use crate::text::{t, tf};
use crate::{make_mold, options};
use serde_json::{Value, json};

fn refuse(why: &str) -> Result<Value, PluginError> {
    refuse_in(Tab::Mold, why)
}

/// Whether a press in the panel would check the mold that **Make mold** just made, not the part
/// (CamCraftLabs#1498). A script, and the dialog of the settings, may check any design.
pub(super) fn stands(params: &Value) -> Result<bool, PluginError> {
    let last = last_check()?.filter(|l| options::is_panel_event(params) && l.made.is_some());
    let Some(last) = last else { return Ok(false) };
    Ok(last.is_mold(&token()?, fingerprint().as_deref()))
}

/// What such a press does: it says that Undo comes first, after what was made (CamCraftLabs#1503),
/// on the panel that is there and so in its language.
pub(super) fn undo_first() -> Result<Value, PluginError> {
    machinability::text::with_language(&language::drawn(), say_undo_first)
}

fn say_undo_first() -> Result<Value, PluginError> {
    let (now, shape) = (token()?, fingerprint());
    let line = match last_check()? {
        Some(last) => last.pressed(&now, shape.as_deref()),
        None => t("mold.made.about").into(),
    };
    status(&line)?;
    ui::show_panel(options::PANEL, true)?;
    Ok(json!({"checked": false, "applied": false, "mold": true, "status": line}))
}

pub(super) fn entry(params: &Value) -> Result<Value, PluginError> {
    let params = &with_pick(params)?;
    let s = settings_for(params)?;
    let marks = hinge_marks(params)?;
    let values = values_for(params)?;
    let machine = options::machine(&values);
    let bodies = parts()?;
    if bodies.len() != 1 {
        return refuse(&make_mold::one_body(&bodies));
    }
    let (token_before, shape_before) = (token()?, fingerprint());
    control::progress(0.1, t("progress.planning"));
    let text = export(&bodies)?;
    let gate = options::gate(&values);
    let mut planned = match make_mold::plan_within(
        &text,
        &s,
        &marks,
        (machine, gate),
        &bodies,
        &model_faces(&bodies),
        Some(limits::memory()),
    ) {
        Ok(p) => p,
        Err(why) => return refuse(&why),
    };
    drop(text);
    // The rows name the faces of the part as it is now: after the mold is made the listener
    // marks them out of date, and an undo gives them back.
    let plan = Some(&planned.made.plan);
    planned
        .panel
        .complete(values.clone(), &s, bodies.len(), plan);
    draw_kept(&planned.panel, &token_before, shape_before)?;
    let mut reply = planned.reply;
    if let Some(why) = &planned.refusal {
        let mut refused = refuse(why)?;
        refused["check"] = reply;
        return Ok(refused);
    }
    control::progress(0.4, t("progress.making"));
    // The shrinkage scales the part itself; every other command makes the mold in the design.
    if let Some(why) = no_place(&bodies[0])? {
        return refuse(why);
    }
    let mut made = Vec::new();
    for (command, args) in &planned.commands {
        match run(command, args) {
            Ok(r) => made.push(r),
            Err(PluginError::CommandFailed(c)) => {
                take_back(&made)?;
                return refuse(&tf(
                    "make.failed",
                    &[("command", command), ("reason", &c.reason)],
                ));
            }
            Err(e) => return Err(e),
        }
    }
    // The view frames the mold that was made, not the part inside the block where the view
    // was before (CamCraftLabs#1515). SolidCraft's Fit frames what is selected, when something is, and
    // a finding or a step leaves its faces selected: so the selection goes first (CamCraftLabs#1546). A
    // refused view command cannot unmake the mold. The call of a program leaves the user's selection
    // and view as they are (CamCraftLabs#1678): Fit would frame what the user selected, not the mold.
    if !quiet::on() {
        let framed =
            run("select.set", &json!({"items": []})).and_then(|_| run("view.fit", &json!({})));
        if let Err(e) = framed {
            say(
                log::Level::Warn,
                &format!("moldability: the view is not framed on the mold ({e:?})"),
            );
        }
    }
    let text = make_mold::made(&planned.made.plan, planned.panel.must());
    // The design is the mold now: the panel says so, and does not send the user to check it.
    // The kept check is the user's: a program's mold is not of it.
    if let Some(last) = last_check()?.filter(|_| !quiet::on()) {
        let last = last.with_made(fingerprint(), &text);
        take_off(&last, &token()?, fingerprint().as_deref())?;
        // The kept panel says the same after the Undo as the record, also when **Show all** or a
        // line that opens draws it again (CamCraftLabs#1546).
        planned.panel.status = last.status.clone();
        write_kept(&planned.panel)?;
        keep(Some(last))?;
    }
    status(&text)?;
    say(log::Level::Info, &format!("moldability: {text}"));
    reply["made"] = json!(true);
    reply["applied"] = json!(true);
    reply["status"] = json!(text);
    Ok(reply)
}
