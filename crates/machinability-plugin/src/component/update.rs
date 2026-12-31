//! Whether the panel says "restart SolidCraft to finish the update" (update.rs,
//! CamCraftLabs#462). Split from component.rs to keep each file short.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::log;
use super::craft::plugin::types::PluginError;
use super::quiet::user_storage;
use super::{say, stored, token};
use crate::update::{KEY, next};

/// Run before each rating or fix, so that the record holds the design token the run started on.
/// Best effort: the note is a hint, and a failure here must not stop the run.
pub(super) fn due() -> bool {
    check().unwrap_or_else(|e| {
        let why = format!("machinability: could not check for a plugin update ({e:?})");
        say(log::Level::Warn, &why);
        false
    })
}

fn check() -> Result<bool, PluginError> {
    let before = stored(KEY)?;
    let used = user_storage::list()?.iter().any(|k| k != KEY);
    let (record, due) = next(before.as_ref(), used, env!("CARGO_PKG_VERSION"), &token()?);
    if before.as_ref() != Some(&record) {
        user_storage::set(KEY, &record.to_string())?;
    }
    Ok(due)
}
