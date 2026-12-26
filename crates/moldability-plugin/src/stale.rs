//! Is the panel's check still of the design as it is now? (CamCraftLabs#566). The last check is
//! kept with the design's token and its shape's fingerprint (the machinability plugin's
//! `rated` module: a fresh token alone does not mean an edit), and the `design.changed` listener
//! compares them. The panel holds one check, so one record is kept.
//! Provenance: our own code against SolidCraft's plugin API (Apache-2.0), v0.60.2.

use crate::steps::{self, Steps};
use crate::text::t;
use machinability_plugin::{listen, rated};
use plugin_panel::Cell;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

/// The user storage key of the record.
pub const KEY: &str = "listener";

/// The check the panel shows, and the status line that goes with it.
#[derive(Debug, Clone, PartialEq)]
pub struct Last {
    pub document_id: String,
    pub revision: Option<String>,
    pub fingerprint: Option<String>,
    pub status: String,
    /// The answer on top and the sentences of the tab Fix (CamCraftLabs#1386): the listener takes
    /// them away when the design is not the checked one, and gives them back when it is again.
    pub top: [String; 2],
    pub step: Vec<(bool, String)>,
}

/// What the listener writes on the panel.
#[derive(Debug, Clone, PartialEq)]
pub struct Shown {
    pub status: String,
    pub cells: Vec<(String, Cell)>,
}

impl Last {
    /// The record of a check of the design `token` names; `None` when it names none.
    pub fn new(token: &Value, fingerprint: Option<String>, status: &str) -> Option<Last> {
        Some(Last {
            document_id: rated::design_id(token)?,
            revision: listen::revision(token),
            fingerprint,
            status: status.into(),
            top: steps::unchecked(),
            step: steps::old(),
        })
    }

    /// The record with the answer and the tab Fix of `steps`.
    pub fn with_steps(mut self, steps: &Steps) -> Last {
        (self.top, self.step) = (steps.top(), steps.lines());
        self
    }

    /// The record after a click under the new token `now`: the same check with another status.
    pub fn moved(self, now: &Value, status: &str) -> Option<Last> {
        let (top, step) = (self.top, self.step);
        let last = Last::new(now, self.fingerprint, status)?;
        Some(Last { top, step, ..last })
    }

    /// The line of a press on the panel when the design `token` names has another shape.
    pub fn why_old(&self, token: &Value) -> &'static str {
        if rated::design_id(token).is_some_and(|id| id != self.document_id) {
            t("status.other_design")
        } else {
            t("status.stale")
        }
    }

    /// The cells that take the answer and the steps of this check off the panel.
    pub fn take_away(&self) -> Vec<(String, Cell)> {
        steps::cells_over(&steps::unchecked(), &steps::old(), &self.step)
    }

    /// The record as user storage keeps it.
    pub fn to_json(&self) -> Value {
        json!({"document_id": self.document_id, "revision": self.revision,
            "fingerprint": self.fingerprint, "status": self.status,
            "top": self.top, "step": self.step})
    }

    /// The record from [`Last::to_json`]'s value; `None` for one that names no design.
    pub fn from_json(v: &Value) -> Option<Last> {
        let text = |key: &str| v.get(key).and_then(Value::as_str).map(String::from);
        Some(Last {
            document_id: text("document_id")?,
            revision: text("revision"),
            fingerprint: text("fingerprint"),
            status: text("status").unwrap_or_default(),
            // A record of a version before the steps has none.
            top: read(v, "top").unwrap_or_else(steps::unchecked),
            step: read(v, "step").unwrap_or_else(steps::old),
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
            return Some(t("status.other_design"));
        }
        if self.is_checked_token(token) {
            return None;
        }
        match (self.fingerprint.as_deref(), fingerprint()) {
            (Some(a), Some(b)) if a == b => None,
            _ => Some(t("status.stale")),
        }
    }

    fn is_checked_token(&self, token: &Value) -> bool {
        let now = listen::revision(token);
        now.is_some() && now == self.revision
    }
}

fn read<T: DeserializeOwned>(v: &Value, key: &str) -> Option<T> {
    serde_json::from_value(v.get(key)?.clone()).ok()
}

/// The listener's reply and what it writes on the panel (`None`: leave the panel as it is).
/// The same shape under a new token (a click on a finding, an undo) gives the check's own
/// status, answer and steps back, in case an edit in between marked it out of date; else "Ready to
/// make" and the steps go away with the shape that they are about (CamCraftLabs#1386).
pub fn changed(
    last: Option<&Last>,
    token: &Value,
    fingerprint: impl FnOnce() -> Option<String>,
) -> (Value, Option<Shown>) {
    let Some(last) = last.filter(|_| rated::design_id(token).is_some()) else {
        return (json!({"checked": false}), None);
    };
    match last.outdated(token, fingerprint) {
        Some(why) => (
            json!({"checked": true, "stale": true}),
            Some(Shown {
                status: why.into(),
                cells: last.take_away(),
            }),
        ),
        None => (
            json!({"checked": true, "stale": false}),
            (!last.is_checked_token(token)).then(|| Shown {
                status: last.status.clone(),
                cells: steps::cells(&last.top, &last.step),
            }),
        ),
    }
}
