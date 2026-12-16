//! Is the panel's check still of the design as it is now? (CamCraftLabs#566). The last check is
//! kept with the design's token and its shape's fingerprint (the machinability plugin's
//! `rated` module: a fresh token alone does not mean an edit), and the `design.changed` listener
//! compares them. The panel holds one check, so one record is kept.
//! Provenance: our own code against SolidCraft's plugin API (Apache-2.0), v0.60.2.

use machinability_plugin::{listen, rated};
use serde_json::{Value, json};

/// The user storage key of the record.
pub const KEY: &str = "listener";
/// The status line when the shape changed after the check.
pub const STALE: &str = "The design has changed since this check: press Check again.";
/// The status line when another open design is active than the checked one.
pub const OTHER_DESIGN: &str = "The panel shows another design's check: press Check again.";

/// The check the panel shows, and the status line that goes with it.
#[derive(Debug, Clone, PartialEq)]
pub struct Last {
    pub document_id: String,
    pub revision: Option<String>,
    pub fingerprint: Option<String>,
    pub status: String,
}

impl Last {
    /// The record of a check of the design `token` names; `None` when it names none.
    pub fn new(token: &Value, fingerprint: Option<String>, status: &str) -> Option<Last> {
        Some(Last {
            document_id: rated::design_id(token)?,
            revision: listen::revision(token),
            fingerprint,
            status: status.into(),
        })
    }

    /// The record as user storage keeps it.
    pub fn to_json(&self) -> Value {
        json!({"document_id": self.document_id, "revision": self.revision,
            "fingerprint": self.fingerprint, "status": self.status})
    }

    /// The record from [`Last::to_json`]'s value; `None` for one that names no design.
    pub fn from_json(v: &Value) -> Option<Last> {
        let text = |key: &str| v.get(key).and_then(Value::as_str).map(String::from);
        Some(Last {
            document_id: text("document_id")?,
            revision: text("revision"),
            fingerprint: text("fingerprint"),
            status: text("status").unwrap_or_default(),
        })
    }

    /// Whether the panel's rows name the faces of a design with the shape `now`: what a click
    /// on a finding needs. The design's id does not say it: SolidCraft gives a design a new one
    /// each time it opens it.
    pub fn is_of_shape(&self, now: Option<&str>) -> bool {
        matches!((self.fingerprint.as_deref(), now), (Some(a), Some(b)) if a == b)
    }

    /// Why the panel's rows are not of the design `token` names as it is now: the status line
    /// to show, or `None` when they are (or `token` names no design). `fingerprint` is called
    /// only when the token is not the checked one.
    fn outdated(
        &self,
        token: &Value,
        fingerprint: impl FnOnce() -> Option<String>,
    ) -> Option<&'static str> {
        if rated::design_id(token)? != self.document_id {
            return Some(OTHER_DESIGN);
        }
        if self.is_checked_token(token) {
            return None;
        }
        match (self.fingerprint.as_deref(), fingerprint()) {
            (Some(a), Some(b)) if a == b => None,
            _ => Some(STALE),
        }
    }

    fn is_checked_token(&self, token: &Value) -> bool {
        let now = listen::revision(token);
        now.is_some() && now == self.revision
    }
}

/// The listener's reply and the panel's new status line (`None`: leave the panel as it is).
/// The same shape under a new token (a click on a finding, an undo) gives the check's own
/// status back, in case an edit in between marked it out of date.
pub fn changed(
    last: Option<&Last>,
    token: &Value,
    fingerprint: impl FnOnce() -> Option<String>,
) -> (Value, Option<String>) {
    let Some(last) = last.filter(|_| rated::design_id(token).is_some()) else {
        return (json!({"checked": false}), None);
    };
    match last.outdated(token, fingerprint) {
        Some(why) => (json!({"checked": true, "stale": true}), Some(why.into())),
        None => (
            json!({"checked": true, "stale": false}),
            (!last.is_checked_token(token)).then(|| last.status.clone()),
        ),
    }
}
