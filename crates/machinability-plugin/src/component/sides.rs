//! The entry of **Try the other sides** (CamCraftLabs#1642), a job: it checks the open part again, tries the
//! other sides and puts the answer at the top of the list. It draws nothing before that, so the first
//! result stands while it runs, and stays when it is cancelled: SolidCraft drops what a cancelled run drew.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{clock, control};
use super::{
    check, draw_kept, intent, keep, load, quiet, settings_of, shown, status, step, to_failure,
    token,
};
use crate::failure;
use crate::other_sides::{self, LIMIT};
use crate::text::t;
use machinability::rotate::{self, Rotation};
use serde_json::{Value, json};

/// The share of the bar that the check of the part takes, before the sides.
const CHECKED: f64 = 0.4;

/// The call of a program (../call.rs) has its answer in the reply alone, for the settings that it gives.
pub(super) fn try_others(params: &Value) -> Result<Value, PluginError> {
    if quiet::on() {
        return Ok(json!({"tried": true, "rotate": hint(params)?}));
    }
    let now = token()?;
    let kept = match load(&now) {
        Ok(Some(_)) if !step::is_current(&now)? => Err(t("status.stale").to_string()),
        Ok(Some(saved)) if !saved.model.sides.ask => Err(t("sides.not_now").to_string()),
        Ok(Some(saved)) => Ok(saved),
        Ok(None) => Err(t("status.not_rated_yet").to_string()),
        Err(why) => Err(why),
    };
    let mut saved = match kept {
        Ok(saved) => saved,
        Err(why) => {
            status(&why)?;
            return Ok(json!({"tried": false, "status": why}));
        }
    };
    let hint = match hint(params) {
        Err(PluginError::Cancelled) => return Err(PluginError::Cancelled),
        // The first result stands, and the line says why there is no other one.
        Err(e) => Some(rotate::failed(&failure::plain(&to_failure(&e)).problem)),
        Ok(hint) => hint,
    };
    saved.model.sides = other_sides::answer(hint.as_ref());
    keep(&now, &saved)?;
    draw_kept(&now, &saved)?;
    shown(&now)?;
    Ok(json!({"tried": true, "rotate": hint, "sides": saved.model.sides}))
}

/// The hint for the open part, with the settings of the run (component.rs `settings_of`).
fn hint(params: &Value) -> Result<Option<Rotation>, PluginError> {
    let start = clock::now();
    let (s, _, _) = intent::settings(&settings_of(params)?)?;
    let rated = check::part(&s)?;
    let (a, trying) = (&rated.analysis, rotate::trying());
    let go_on = |done: f64| {
        control::progress((CHECKED + (1.0 - CHECKED) * done) as f32, &trying);
        !control::cancelled() && clock::now().saturating_sub(start) < LIMIT
    };
    let hint = rotate::hint(&a.file, &rated.brep, a, &rated.settings, &go_on);
    if control::cancelled() {
        return Err(PluginError::Cancelled);
    }
    Ok(hint)
}
