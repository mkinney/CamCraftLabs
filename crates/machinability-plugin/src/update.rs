//! The first ratings after a plugin update without a SolidCraft restart (CamCraftLabs#462).
//!
//! SolidCraft draws its "The plugin could not refresh after the design changed" banner above the
//! panel from its own record of the listener's last failure. Installing an update keeps that
//! record, and only a listener run that ends well clears it; a rating changes no design token, so
//! it starts no listener. After an update from 0.2.0, whose listener failed, the old version's
//! banner therefore stayed, also after **Rate**, until the next design change or a restart. A
//! plugin cannot clear it: no host call reaches it, and a design edit made only to start the
//! listener would add an undo step. So the panel's status says what to do ([`NOTE`]).
//!
//! When to say it: the plugin keeps its version and, after an update, the design token of its
//! first run. While the token is still that one, no design change has started the listener and
//! the old banner can still be there. A new token (an edit, an undo, a reopened design, a
//! restart) ends it; the listener that such a change starts also replaces the status line.
//! Provenance: our own code; SolidCraft 0.61.0's behaviour from its `docs/plugins.md` ("Design
//! revisions and notifications") and source (Apache-2.0: `plugin/events.rs`, `plugin_events.rs`).

use serde_json::{Value, json};

/// The user storage key of the record.
pub const KEY: &str = "update";
/// The reply field of `rate` that repeats [`NOTE`] when the panel shows it.
pub const REPLY_KEY: &str = "update_note";
/// The panel's status line in place of `rated::RATED` while the old version's banner may remain.
pub const NOTE: &str = "Plugin updated: restart SolidCraft to finish the update if \"could not refresh\" still shows above.";

/// The record to store and whether the panel shows [`NOTE`], at the start of a run of version
/// `version` on the design `token` names. `stored` is the record of the run before; `used` says
/// whether the plugin has any other stored data, so that a first install is not an update
/// (0.2.2 and older kept no version).
pub fn next(stored: Option<&Value>, used: bool, version: &str, token: &Value) -> (Value, bool) {
    let field = |key: &str| stored.and_then(|s| s.get(key)).filter(|v| !v.is_null());
    let same_version = field("version").and_then(Value::as_str) == Some(version);
    let open = crate::rated::design_id(token).is_some();
    let due = open
        && if same_version {
            field("token") == Some(token)
        } else {
            used || stored.is_some()
        };
    let kept = if due { token.clone() } else { Value::Null };
    (json!({"version": version, "token": kept}), due)
}
