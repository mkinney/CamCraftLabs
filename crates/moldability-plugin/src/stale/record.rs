//! The record of the last check as user storage keeps it: the fields of [`Last::to_json`], read in
//! one pass and written back with the count of the tab Mold's rows, for the listener runs on a
//! small fixed fuel (CamCraftLabs#566, CamCraftLabs#1512).
//! Provenance: our own code against SolidCraft's plugin API (Apache-2.0), v0.60.2.

use super::{Last, Made};
use crate::steps;
use plugin_panel::lines::{Tab, TabLine};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

/// The record as user storage keeps it, for [`Last::from_text`]: the same fields as
/// [`Last::to_json`], read in one pass. A field an older version did not keep is `None`, and a
/// version before the grey buttons has no `on`, whose steps then stand without any button.
#[derive(Deserialize)]
struct Record {
    document_id: String,
    #[serde(default)]
    revision: Option<String>,
    #[serde(default)]
    fingerprint: Option<String>,
    #[serde(default)]
    status: String,
    #[serde(default)]
    top: Option<[String; 2]>,
    #[serde(default)]
    step: Option<Vec<(bool, String)>>,
    #[serde(default)]
    on: Option<String>,
    #[serde(default)]
    say: Option<[Vec<String>; 3]>,
    #[serde(default)]
    made: Option<Made>,
    #[serde(default)]
    /// The count of the rows of the tab Mold, which stands under [`crate::stale::MOLD_KEY`]: the count alone,
    /// for the listener empties the rows without reading the tab (CamCraftLabs#1512).
    mold_rows: Option<usize>,
}

impl From<Record> for Last {
    fn from(r: Record) -> Last {
        // The steps of a version before the grey buttons would stand without any button.
        let (top, step) = if r.on.is_some() {
            (r.top, r.step)
        } else {
            (None, None)
        };
        Last {
            document_id: r.document_id,
            revision: r.revision,
            fingerprint: r.fingerprint,
            status: r.status,
            top: top.unwrap_or_else(steps::unchecked),
            step: step.unwrap_or_else(steps::old),
            on: r.on.unwrap_or_default(),
            say: r.say.unwrap_or_default(),
            made: r.made,
            mold: None,
            mold_rows: r.mold_rows.unwrap_or(0),
        }
    }
}

impl Last {
    /// The record as user storage keeps it. The tab Mold stands under [`crate::stale::MOLD_KEY`], kept without
    /// the full text of its closed lines; the record keeps the count of its rows, for the
    /// listener empties them without reading the tab (CamCraftLabs#1512).
    pub fn to_json(&self) -> Value {
        json!({"document_id": self.document_id, "revision": self.revision,
            "fingerprint": self.fingerprint, "status": self.status,
            "top": self.top, "step": self.step, "on": self.on, "say": self.say, "made": self.made,
            "mold_rows": self.mold_rows})
    }

    /// The record as user storage keeps it, parsed in one pass: the fields of [`Last::to_json`]
    /// land straight in a [`Last`], without a [`Value`] between (CamCraftLabs#1512: the listener
    /// runs on a small fixed fuel, and the record now carries the tab Mold). A record whose fields
    /// do not read falls back to [`Last::from_json`], which keeps the defaults of the fields it
    /// cannot read.
    pub fn from_text(text: &str) -> Option<Last> {
        match serde_json::from_str::<Record>(text) {
            Ok(record) => Some(record.into()),
            Err(_) => serde_json::from_str::<Value>(text)
                .ok()
                .and_then(|v| Last::from_json(&v)),
        }
    }

    /// The record from [`Last::to_json`]'s value; `None` for one that names no design.
    pub fn from_json(v: &Value) -> Option<Last> {
        let text = |key: &str| v.get(key).and_then(Value::as_str).map(String::from);
        // The steps of a version before the grey buttons would stand without any button.
        let on = text("on");
        let kept = |key| v.get(key).filter(|_| on.is_some());
        Some(Last {
            document_id: text("document_id")?,
            revision: text("revision"),
            fingerprint: text("fingerprint"),
            status: text("status").unwrap_or_default(),
            top: kept("top").and_then(read).unwrap_or_else(steps::unchecked),
            step: kept("step").and_then(read).unwrap_or_else(steps::old),
            on: on.unwrap_or_default(),
            say: v.get("say").and_then(read).unwrap_or_default(),
            made: v.get("made").and_then(read),
            mold: None,
            mold_rows: v
                .get("mold_rows")
                .and_then(Value::as_u64)
                .and_then(|n| usize::try_from(n).ok())
                .unwrap_or(0),
        })
    }
}

/// The tab Mold as [`crate::stale::MOLD_KEY`] keeps it: each closed line's text without its full text, the open
/// line with its text — the listener draws the tab as the check left it, and a click on a "+" line
/// reads the full text from the kept panel of the work folder, never from the tab (CamCraftLabs#1512).
pub fn kept_tab(mold: &Tab) -> Tab {
    Tab {
        lines: mold
            .lines
            .iter()
            .enumerate()
            .map(|(n, l)| TabLine {
                text: l.text.clone(),
                why: l.why.as_ref().map(|why| {
                    if mold.open == Some(n) {
                        why.clone()
                    } else {
                        String::new()
                    }
                }),
            })
            .collect(),
        open: mold.open,
    }
}

fn read<T: DeserializeOwned>(v: &Value) -> Option<T> {
    T::deserialize(v).ok()
}
