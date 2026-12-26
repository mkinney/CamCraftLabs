//! The `design.changed` listener's run (CamCraftLabs#309, #384). Split from component.rs to keep
//! each file short. Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::{log, user_storage};
use super::{data, fingerprint, say, status, token, top};
use crate::options;
use serde_json::Value;

/// The `design.changed` listener (and the same check from the Plugins menu): when the design's
/// shape is not the rated one, the panel says so; a new token with the same shape (a row click,
/// a rating, an undo and redo) does not (rated.rs). Another open design shows its own rating,
/// or says it has none (CamCraftLabs#309). A listener may not export or analyze (it is
/// read-only, with a small budget), so it does not rate again by itself; `inspect.measure` is a
/// read-only command, and so is `storage.get`, which says whether the requirement or the intent
/// changed (CamCraftLabs#1386). It reads only its own small record (listen.rs, CamCraftLabs#384): the
/// whole `ratings` would cost too much of its fixed fuel.
pub(super) fn changed(params: &Value) -> Result<Value, PluginError> {
    let now = match options::event_design(params) {
        Some(d) => d,
        None => token()?,
    };
    let text = user_storage::get(crate::listen::KEY)?;
    let state = crate::listen::read_or_log(text.as_deref(), |why| say(log::Level::Warn, why));
    let checked = crate::listen::check(&state, &now, fingerprint);
    let (reply, shown) = crate::listen::shown(&state, checked, data);
    if let Some(shown) = shown {
        status(&shown.status)?;
        if let Some(rows) = &shown.top {
            top(rows)?;
        }
    }
    Ok(reply)
}
