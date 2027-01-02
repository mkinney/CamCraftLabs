//! The entry of **Try the other sides** (CamCraftLabs#1642), a job: it checks the open part again, tries the
//! other sides and puts the answer at the top of the list. It draws nothing before that, so the first
//! result stands while it runs, and stays when it is cancelled: SolidCraft drops what a cancelled run drew.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{clock, control};
use super::quiet::{self, user_storage};
use super::{
    check, draw_kept, intent, keep, load, remember, requirement, settings_of, shown, status, step,
    tapped, to_failure, token,
};
use crate::failure;
use crate::list::{Model, Saved};
use crate::other_sides::{self, LIMIT};
use crate::text::t;
use machinability::rotate::{self, Rotation};
use serde_json::{Value, json};

/// The share of the bar that the check of the part takes, before the sides.
const CHECKED: f64 = 0.4;

/// The call of a program (../call.rs) has its answer in the reply alone, for the settings that it gives.
pub(super) fn try_others(params: &Value) -> Result<Value, PluginError> {
    if quiet::on() {
        let (rated, hint) = tried(params)?;
        return Ok(reply(&rated, hint.as_ref()));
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
    let (mut out, hint) = match tried(params) {
        Err(PluginError::Cancelled) => return Err(PluginError::Cancelled),
        // The first result stands, and the line says why there is no other one.
        Err(e) => {
            let hint = rotate::failed(&failure::plain(&to_failure(&e)).problem);
            (json!({"tried": true, "rotate": hint}), Some(hint))
        }
        Ok((rated, hint)) => {
            if other_sides::take(&mut saved.model, &rated.model) {
                saved = whole(&now, saved.model, &rated)?;
            }
            (reply(&rated, hint.as_ref()), hint)
        }
    };
    // With other settings the part may need no other side: then the rating's own words stand.
    if hint.is_some() || saved.model.sides.ask {
        let from = saved.model.sides.from.take();
        saved.model.sides = other_sides::answer(hint.as_ref(), from);
    }
    keep(&now, &saved)?;
    draw_kept(&now, &saved)?;
    shown(&now)?;
    out["sides"] = json!(saved.model.sides);
    Ok(out)
}

/// The panel of the design `now` names with the whole new rating `rated`, whose `model` it gets: nothing is chosen
/// in it, as after **Check part**.
fn whole(now: &Value, model: Model, rated: &crate::Rated) -> Result<Saved, PluginError> {
    let resting = model.steps.as_ref().map(|s| s.resting());
    let resting = resting.unwrap_or_else(|| t("status.rated").to_string());
    let saved = Saved::new(model, resting.as_str());
    tapped::keep(now, &rated.analysis)?;
    step::select(&saved.model, false);
    remember(now, &saved, &resting)?;
    user_storage::remove("row")?;
    Ok(saved)
}

/// The hint, and the score and the verdict of the part with it (CamCraftLabs#1644).
fn reply(rated: &crate::Rated, hint: Option<&Rotation>) -> Value {
    let a = &rated.analysis;
    json!({"tried": true, "rotate": hint, "score": a.score, "verdict": a.verdict})
}

/// The open part rated with the settings of the run (component.rs `settings_of`), and the hint for it.
fn tried(params: &Value) -> Result<(crate::Rated, Option<Rotation>), PluginError> {
    let start = clock::now();
    let (s, used, design) = intent::settings(&settings_of(params)?)?;
    let mut rated = check::part(&s)?;
    let (a, trying) = (&rated.analysis, rotate::trying());
    let go_on = |done: f64| {
        control::progress((CHECKED + (1.0 - CHECKED) * done) as f32, &trying);
        !control::cancelled() && clock::now().saturating_sub(start) < LIMIT
    };
    let hint = rotate::hint(&a.file, &rated.brep, a, &rated.settings, &go_on);
    if control::cancelled() {
        return Err(PluginError::Cancelled);
    }
    let sides = other_sides::answer(hint.as_ref(), rated.model.sides.from.clone());
    (sides.settle(&mut rated)).map_err(PluginError::Unsupported)?;
    crate::requirement::add(&mut rated, requirement::current()?.as_deref());
    crate::intent::add(&mut rated, used, design.as_ref());
    Ok((rated, hint))
}
