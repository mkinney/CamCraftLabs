//! The second `design.changed` listener, the step into the workspace on another design than the checked one,
//! and what a check keeps for both (CamCraftLabs#1515). The rules are ../lists.rs, tested natively.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.76.0.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::user_storage;
use super::drawn::{draw_over, failed, first, first_tab, keep, noted, status_over};
use super::{fingerprint, stored, token};
use crate::stale::Last;
use crate::{lists, mold_rows};
use machinability_plugin::{options, rated};
use plugin_panel::Cell;
use serde_json::{Value, json};

/// Keeps for the listeners what they need of the drawn `cells`, whose record is `last`. Tables that
/// are too long or have no room in the user storage are not kept, and stay as they are.
pub(super) fn keep_for(cells: &[(String, Cell)], last: Option<Last>) -> Result<(), PluginError> {
    let kept = lists::keep(cells, last, &first_tab()?, failed()?.as_ref());
    user_storage::set(mold_rows::KEY, &kept.mold)?;
    keep(kept.last)?;
    let set = |key, text: &str| user_storage::set(key, text);
    let done = kept.lists.is_some_and(|[rows, counts]| {
        set(lists::KEY, &rows).is_ok() && set(lists::COUNTS, &counts).is_ok()
    });
    if !done {
        user_storage::remove(lists::KEY)?;
        user_storage::remove(lists::COUNTS)?;
    }
    Ok(())
}

/// Draws the whole page of the design `now` names, which has no check of its own. The step into the
/// workspace (`entered`) does not clear the panel of the check `last`: its rows keep their ids for the way
/// back. A panel whose tables are not kept, as by a version before, has none and is cleared.
pub(super) fn page(last: Option<&Last>, now: &Value, entered: bool) -> Result<(), PluginError> {
    let counts = user_storage::get(lists::COUNTS)?;
    let Some((last, counts)) = last.zip(counts).filter(|_| entered) else {
        return first(now, entered);
    };
    let failed = failed()?.map(|f| f.as_of(now, fingerprint));
    let (tab, values) = (first_tab()?, stored("settings")?);
    let status = status_over("", Some(last))?.len();
    draw_over(lists::entered(
        last,
        (failed.as_ref(), &tab, values.as_ref()),
        now,
        (&noted()?.unwrap_or_default(), status),
        Some(&counts),
    ))
}

/// Draws the tabs All and Pour for the design `now` names: those of the check on its own design, else none of
/// their rows. Gives whether they are the check's, and nothing when it leaves them as they are. It writes no
/// storage, so a listener may call it.
pub(super) fn draw(now: &Value) -> Result<Option<bool>, PluginError> {
    let (checked, id) = (stored(lists::DESIGN)?, rated::design_id(now));
    let (Some(checked), Some(id)) = (checked, id) else {
        return Ok(None);
    };
    let Some(counts) = user_storage::get(lists::COUNTS)? else {
        return Ok(None);
    };
    let own = checked == *id;
    draw_over(if own {
        lists::back(user_storage::get(lists::KEY)?.as_deref())
    } else {
        lists::page(Some(&counts))
    })?;
    Ok(Some(own))
}

/// The second `design.changed` listener: SolidCraft gives each one its own fuel. Without a check `changed`
/// draws every table itself.
pub(super) fn changed(params: &Value) -> Result<Value, PluginError> {
    let now = match options::event_design(params) {
        Some(d) => d,
        None => token()?,
    };
    Ok(json!({"lists_of_the_check": draw(&now)?}))
}
