//! What is kept of a rating for the next click: the ratings of the last designs in the user storage with
//! the listener's small record of them, and the panel of each one in the work folder. The rules are
//! ../rated.rs, ../saved.rs and ../listen.rs, tested natively. Split from component.rs to keep each file
//! short.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::files;
use super::craft::plugin::types::PluginError;
use super::quiet::{self, user_storage};
use super::{data, fingerprint, invalid, step, stored, to_failure};
use crate::failure;
use crate::list::Saved;
use serde_json::Value;

/// Stores the rating the panel now shows as the rating of the design `token` names, with its
/// shape's fingerprint (rated.rs; one rating per open design, CamCraftLabs#309), the answer on
/// top and the design's data that it used.
pub(super) fn remember(token: &Value, saved: &Saved, status: &str) -> Result<(), PluginError> {
    let record = crate::rated::record(token, fingerprint(), status);
    let top = crate::steps::top(&saved.model);
    store_rating(token, crate::rated::with_top(record, top, data()))
}

/// The panel of the design `token` names, as the work folder keeps it (list.rs): `Ok(None)` when
/// the design has none (no file, one that an older version emptied, or no current rating), `Err` with a sentence for the status line
/// when the file is there but does not read (saved.rs; other read errors fail the whole run).
pub(super) fn load(token: &Value) -> Result<Option<Saved>, String> {
    use crate::saved::{self, Read};
    if step::rated_id(token).is_none() {
        return Ok(None);
    }
    let Some(file) = panel_file(token).map_err(|e| failure::plain(&to_failure(&e)).problem)? else {
        return Ok(None);
    };
    let read = match files::read_file(crate::WORK_GRANT, &file) {
        Ok(bytes) => Read::Bytes(bytes),
        Err(PluginError::InvalidInput(f)) if saved::is_missing(&f.field, &f.reason) => {
            Read::Missing
        }
        Err(e) => Read::Failed(failure::plain(&to_failure(&e)).problem),
    };
    saved::panel(read)
}

/// The work-folder file of the panel of the design `token` names (rated.rs `panel_file`).
fn panel_file(token: &Value) -> Result<Option<String>, PluginError> {
    Ok(crate::rated::panel_file(stored("ratings")?.as_ref(), token))
}

/// Stores the ratings with `record` for the design `token` names.
pub(super) fn store_rating(token: &Value, record: Value) -> Result<(), PluginError> {
    let before = stored("ratings")?;
    let all = crate::rated::with_rating(before.as_ref(), token, record);
    user_storage::set("ratings", &all.to_string())?;
    let shown = stored("shown")?;
    keep_listener(Some(&all), shown.as_ref().and_then(Value::as_str))
}

/// Stores the listener's small record next to the ratings and the shown design it is made of
/// (listen.rs, CamCraftLabs#384); every call that stores either one calls this.
pub(super) fn keep_listener(
    ratings: Option<&Value>,
    shown: Option<&str>,
) -> Result<(), PluginError> {
    let record = crate::listen::record(ratings, shown);
    let text = serde_json::to_string(&record).map_err(|e| invalid("listener", e))?;
    user_storage::set(crate::listen::KEY, &text)
}

/// Keeps the panel of the design `token` names in the work folder, for the next click.
pub(super) fn keep(token: &Value, saved: &Saved) -> Result<(), PluginError> {
    if quiet::on() {
        return Ok(());
    }
    let Some(file) = panel_file(token)? else {
        return Ok(());
    };
    let text = serde_json::to_vec(saved).map_err(|e| invalid("panel", e))?;
    files::write_file(crate::WORK_GRANT, &file, &text)
}
