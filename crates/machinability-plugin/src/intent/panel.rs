//! The machining intent in the panel (CamCraftLabs#396): the sentence under the score that says
//! what a rating used, the design's intent or the plugin settings, and the values the panel's
//! **Edit intent** button (and the ribbon's **Intent**) opens the `set-intent` dialog with.
//! Provenance: our own code.

use super::{Intent, MACHINES, REMOVE_ALL, stored};
use crate::text::{t, tf};
use serde_json::{Value, json};

/// The entry of **Edit intent** and **Intent**: opens [`SET_ENTRY`]'s dialog filled in.
pub const EDIT_ENTRY: &str = "intent-edit";
/// The entry whose dialog **Edit intent** opens: the one that changes the design's intent.
pub const SET_ENTRY: &str = "set-intent";

/// The panel's sentence of an intent: "Rated with the design's intent: ...".
pub fn line(i: &Intent) -> String {
    let mut parts = Vec::new();
    if let Some(m) = &i.material {
        parts.push(m.clone());
    }
    if let Some(m) = &i.machine {
        let title = MACHINES
            .iter()
            .find(|(id, _)| id == m)
            .map_or(m.as_str(), |(_, title)| t(title));
        parts.push(title.to_string());
    }
    if let Some(f) = i.finish_ra {
        parts.push(tf("intent.finish", &[("ra", &f)]));
    }
    if let Some(d) = i.tool_min_diameter {
        parts.push(tf("intent.tool", &[("diameter", &d)]));
    }
    if let Some([x, y, z]) = i.stock {
        parts.push(tf("intent.stock", &[("x", &x), ("y", &y), ("z", &z)]));
    }
    if let Some(h) = i.hardened {
        parts.push(
            t(if h {
                "intent.hardened"
            } else {
                "intent.not_hardened"
            })
            .to_string(),
        );
    }
    if let Some(q) = i.square_fit {
        parts.push(
            t(if q {
                "intent.square_fit"
            } else {
                "intent.no_square_fit"
            })
            .to_string(),
        );
    }
    tf("intent.rated", &[("intent", &parts.join(", "))])
}

/// The panel's sentence of a rating: the design's intent, or that it keeps none.
pub fn sentence(design: Option<&Intent>) -> String {
    design.map_or_else(|| t("intent.none").to_string(), line)
}

/// The dialog's word for a yes or no that may be left out.
fn word(v: Option<bool>) -> &'static str {
    match v {
        Some(true) => "yes",
        Some(false) => "no",
        None => "",
    }
}

/// The `set-intent` dialog values of intent `i`: a field it leaves out is empty or 0 (keep).
fn values(i: &Intent) -> Value {
    let [x, y, z] = i.stock.unwrap_or([0.0; 3]);
    json!({"material": i.material.clone().unwrap_or_default(),
           "machine": i.machine.clone().unwrap_or_default(),
           "finish_ra": i.finish_ra.unwrap_or(0.0),
           "tool_min_diameter": i.tool_min_diameter.unwrap_or(0.0),
           "stock_x": x, "stock_y": y, "stock_z": z,
           "hardened": word(i.hardened), "square_fit": word(i.square_fit),
           "remove": ""})
}

/// The values **Edit intent** opens the `set-intent` dialog with: the design's intent, or, when
/// the design keeps none, the plugin's saved settings (`saved`, the rate dialog's values) as a
/// first intent, so that OK without a change rates as before. Tool directions that are not one
/// of [`MACHINES`] are left empty, so the settings keep them.
pub fn dialog(design: Option<&Intent>, saved: &Value) -> Value {
    if let Some(i) = design {
        return values(i);
    }
    let s = crate::options::settings(saved).unwrap_or_default();
    // As `settings` reads them: no tool directions are the top only.
    let d = saved
        .get("directions")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|d| !d.is_empty())
        .unwrap_or("3axis");
    values(&Intent {
        material: Some(s.material),
        machine: MACHINES
            .iter()
            .any(|(id, _)| *id == d)
            .then(|| d.to_string()),
        finish_ra: Some(s.finish_ra),
        tool_min_diameter: Some(2.0 * s.tool_min_radius),
        stock: s.stock,
        hardened: Some(s.hardened),
        // The settings say nothing about it.
        square_fit: None,
    })
}

/// The dialog values for the design's document (`storage.get`'s `document`): [`dialog`], or,
/// when the stored intent does not read, every field empty and `remove` set to all, so that OK
/// takes the bad intent out.
pub fn edit_values(document: &Value, saved: &Value) -> Value {
    match stored(document) {
        Ok(design) => dialog(design.as_ref(), saved),
        Err(_) => {
            let mut v = values(&Intent::default());
            v["remove"] = json!(REMOVE_ALL);
            v
        }
    }
}
