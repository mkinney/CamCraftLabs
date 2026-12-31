//! The second `design.changed` listener, and what a check keeps for it and for the step into the workspace
//! (CamCraftLabs#1515). The rules are ../lists.rs, tested natively.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.76.0.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::user_storage;
use super::drawn::{draw_over, failed, first_tab, keep};
use super::{stored, token};
use crate::stale::Last;
use crate::{lists, mold_rows};
use machinability_plugin::{options, rated};
use plugin_panel::{Cell, kept_rows};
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

/// Whether the tables of the check are kept. A panel whose tables are not, as by a version before, is cleared
/// by the step into the workspace on another design; else its rows keep their ids for the way back.
pub(super) fn kept() -> Result<bool, PluginError> {
    Ok(user_storage::get(lists::COUNTS)?.is_some())
}
/// Whether the kept tables are short enough for a run that is not the second listener's
/// (CamCraftLabs#1597), as the step into the workspace is: then the page of another design does not
/// wait for the second listener.
pub(super) fn short_counts() -> Result<bool, PluginError> {
    Ok(user_storage::get(lists::COUNTS)?.is_some_and(|c| kept_rows::few(&c)))
}

/// Draws the tabs All and Pour for the design `now` names: those of the check on its own design, else none of
/// their rows. Gives whether they are the check's, and nothing when it leaves them as they are. The
/// step into the workspace (`entered`) has fuel for a short list of the check alone. It writes no storage, so
/// a listener may call it.
pub(super) fn draw(now: &Value, entered: bool) -> Result<Option<bool>, PluginError> {
    let (checked, id) = (stored(lists::DESIGN)?, rated::design_id(now));
    let (Some(checked), Some(id)) = (checked, id) else {
        return Ok(None);
    };
    let Some(counts) = user_storage::get(lists::COUNTS)? else {
        return Ok(None);
    };
    let own = checked == *id;
    if own && entered && !kept_rows::few(&counts) {
        return Ok(None);
    }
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
    Ok(json!({"lists_of_the_check": draw(&now, false)?}))
}
