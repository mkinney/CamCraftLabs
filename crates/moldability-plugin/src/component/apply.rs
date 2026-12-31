//! The entries `fix-draft` and `fix-corners` (CamCraftLabs#565). SolidCraft makes one plugin call
//! one undo step and rolls the whole call back when it fails (its `docs/plugins.md`). A fix that
//! the check after does not accept is deleted again and the call succeeds, so the panel can say
//! why; an error that leaves the design changed fails the call.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{control, log, ui_v2 as ui};
use super::drawn::{current, draw_kept, last_check, status};
use super::{
    checked, export, fingerprint, hinge_marks, invalid, limits, no_place, parts, run, say,
    settings_for, step, token, values_for, with_pick,
};
use crate::fix::{self, Kind};
use crate::mold_tab;
use crate::options::{self, PANEL};
use crate::report::LONG_STATUS_ROWS;
use crate::stale;
use crate::text::{t, tf};
use plugin_panel::{WIDTH, wrap};
use serde_json::{Value, json};

/// The tab that says why nothing was changed, when the reason is too long for the status rows.
#[derive(Clone, Copy)]
pub(super) enum Tab {
    Fix,
    Mold,
}

/// A fix that changes nothing: the panel says why.
fn refuse(why: &str) -> Result<Value, PluginError> {
    refuse_in(Tab::Fix, why)
}

/// The refusal of a press that arrives while the design has no current check
/// (CamCraftLabs#1597): one plain line, "Press Check part first", and nothing is changed. The
/// button is grey then, but a press can still arrive (a race with the listener, a script).
pub(super) fn unchecked() -> Result<Value, PluginError> {
    let text = t("step.press");
    status(text)?;
    ui::show_panel(PANEL, true)?;
    say(log::Level::Info, &format!("moldability: {text}"));
    Ok(crate::reply::refused(text))
}

/// Whether a press in the panel arrives while the design has no current check
/// (CamCraftLabs#1597): the one rule of [`stale::current`], not a list of buttons. The mold that
/// was made of the checked part is not such a press: it says to press Undo first
/// (CamCraftLabs#1503), not "Press Check part first".
pub(super) fn unchecked_press(params: &Value) -> Result<bool, PluginError> {
    if !options::is_panel_event(params) {
        return Ok(false);
    }
    let last = last_check()?;
    let (now, shape) = (token()?, fingerprint());
    if last
        .as_ref()
        .is_some_and(|l| l.is_mold(&now, shape.as_deref()))
    {
        return Ok(false);
    }
    Ok(!stale::current(last.as_ref(), &now, shape.as_deref()))
}

/// Whether a press in the panel arrives while the record is of another design
/// (CamCraftLabs#1597): the presses that only draw the check say "Press Check part first" then,
/// as the presses that act on it do. A design with no record at all keeps its own line ("not
/// checked yet"), and the mold keeps its own (CamCraftLabs#1503): both name their own design.
pub(super) fn press_on_another_design(params: &Value) -> Result<bool, PluginError> {
    if !options::is_panel_event(params) {
        return Ok(false);
    }
    let Some(last) = last_check()? else {
        return Ok(false);
    };
    Ok(!last.is_of_design(&token()?))
}

/// [`refuse`] for the buttons of `tab`.
pub(super) fn refuse_in(tab: Tab, why: &str) -> Result<Value, PluginError> {
    let text = tf("fix.nothing", &[("why", &why)]);
    let long = wrap(&text, WIDTH).len() > LONG_STATUS_ROWS;
    // The tab Make mold always keeps the reason: its button goes grey with it.
    let panel = if long || matches!(tab, Tab::Mold) {
        current()?.ok()
    } else {
        None
    };
    match panel {
        Some(mut panel) => {
            panel.status = match tab {
                Tab::Fix => {
                    panel.steps.told = Some(text.clone());
                    t("fix.nothing.see_fix")
                }
                Tab::Mold => {
                    mold_tab::told(&mut panel.mold, why);
                    panel.mold_ready = false;
                    if long {
                        t("fix.nothing.see_mold")
                    } else {
                        &text
                    }
                }
            }
            .into();
            draw_kept(&panel, &token()?, fingerprint())?;
        }
        None => status(&text)?,
    }
    ui::show_panel(PANEL, true)?;
    say(log::Level::Info, &format!("moldability: {text}"));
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
    if unchecked_press(params)? {
        return unchecked();
    }
    let params = &with_pick(params)?;
    let (s, values) = (settings_for(params)?, values_for(params)?);
    let marks = hinge_marks(params)?;
    let finding = fix::finding_param(params).map_err(|e| invalid("finding", e))?;
    let bodies = parts()?;
    if bodies.len() != 1 {
        return refuse(&tf("fix.one_body", &[("n", &bodies.len())]));
    }
    // The steps to go on from: of this shape, checked with the same settings.
    let same = |k: &crate::kept::Kept| crate::language::same_check(&k.values, &values);
    let old = current()?.ok().filter(same);
    control::progress(0.1, t("progress.checking"));
    let text = export(&bodies)?;
    // The second check uses the memory of the first again: WebAssembly memory never shrinks, so
    // asked again it would look used up.
    let memory = limits::memory();
    let named = (bodies.as_slice(), &[][..]);
    let before = checked(&text, &s, &marks, named, memory)?.check;
    let brep = machinability_web::step::read(&text).map_err(PluginError::Unsupported)?;
    let plan = match fix::plan(&before, &brep, kind, finding) {
        Ok(plan) => plan,
        Err(why) => return refuse(&why),
    };
    drop((brep, text));
    control::progress(0.4, t("progress.changing"));
    if let Some(why) = no_place(&bodies[0])? {
        return refuse(why);
    }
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
    let after = export(&bodies).and_then(|text| checked(&text, &s, &marks, named, memory));
    let mut after = match after {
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
    let panel = &mut after.panel;
    panel.status = match &old {
        Some(old) => panel.steps.follow(&old.steps),
        None => text.clone(),
    };
    panel.steps.told = Some(text.clone());
    after.complete(values, &s, &marks, &bodies, bodies.len());
    let panel = &after.panel;
    // The panel now shows the check of the changed design: the listener must not call it stale.
    draw_kept(panel, &token()?, fingerprint())?;
    step::select(&panel.steps, false);
    say(log::Level::Info, &format!("moldability: {text}"));
    Ok(crate::reply::fixed(
        &plan,
        fix::left(&after.check, kind),
        &text,
        after.reply,
    ))
}
