//! The entry `make-mold` (CamCraftLabs#576): plans the mold of the open design (make_mold.rs),
//! draws the part check with the mold's findings in the panel, and runs the commands of the
//! plan. SolidCraft makes one plugin call one undo step. A mold that cannot be planned or does
//! not fit is refused with the reason and nothing is changed; a command that fails takes back
//! what the call made.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::apply::{refuse, take_back};
use super::craft::plugin::types::PluginError;
use super::craft::plugin::{control, log};
use super::{
    Last, bodies, draw, export, fingerprint, hinge_marks, keep, model_faces, run, say,
    settings_for, status, token, values_for, with_pick,
};
use crate::{make_mold, options};
use serde_json::{Value, json};

pub(super) fn entry(params: &Value) -> Result<Value, PluginError> {
    let params = &with_pick(params)?;
    let s = settings_for(params)?;
    let marks = hinge_marks(params)?;
    let values = values_for(params)?;
    let machine = options::machine(&values);
    let bodies = bodies()?;
    if bodies.len() != 1 {
        return refuse(&format!(
            "Make mold takes a design with one body; this one has {}.",
            bodies.len()
        ));
    }
    let (token_before, shape_before) = (token()?, fingerprint());
    control::progress(0.1, "planning the mold");
    let text = export()?;
    let gate = options::gate(&values);
    let planned = match make_mold::plan_marked(
        &text,
        &s,
        &marks,
        (machine, gate),
        &bodies,
        &model_faces(&bodies),
    ) {
        Ok(p) => p,
        Err(why) => return refuse(&why),
    };
    drop(text);
    // The rows name the faces of the part as it is now: after the mold is made the listener
    // marks them out of date, and an undo gives them back.
    draw(planned.cells)?;
    keep(Last::new(
        &token_before,
        shape_before,
        crate::report::CHECKED,
    ))?;
    let mut reply = planned.reply;
    if let Some(why) = &planned.refusal {
        let mut refused = refuse(why)?;
        refused["check"] = reply;
        return Ok(refused);
    }
    control::progress(0.4, "making the mold");
    let mut made = Vec::new();
    for (command, args) in &planned.commands {
        match run(command, args) {
            Ok(r) => made.push(r),
            Err(PluginError::CommandFailed(c)) => {
                take_back(&made)?;
                return refuse(&format!("SolidCraft could not do {command}: {}", c.reason));
            }
            Err(e) => return Err(e),
        }
    }
    let text = make_mold::status(&planned.made.plan);
    status(&text)?;
    say(log::Level::Info, &format!("moldability: {text}"));
    reply["made"] = json!(true);
    reply["applied"] = json!(true);
    reply["status"] = json!(text);
    Ok(reply)
}
