//! The dialog of the `intent` entry (CamCraftLabs#396) and the values **Edit intent** opens it
//! with: the design's intent, or the plugin settings when the design keeps none.
//! Provenance: our own form; the material and finish choices are the machinability crate's lists.

use super::{DEFAULT_MACHINE, Intent, MACHINES, MAX_TOOL_DIAMETER, Source, UNSET};
use crate::options::NO_LIMIT;
use serde_json::{Map, Value, json};

/// The `stock` choice that shows the three stock fields.
const GIVEN: &str = "given";

/// A finish choice as the dialog sends it: the Ra in µm as text (`3.2`, `1.6`).
fn finish_value(ra: f64) -> String {
    ra.to_string()
}

/// The `intent` entry's input schema. SolidCraft draws the fields in the order of their keys:
/// finish, machine, material, stock (the choice, then its sizes), tool_diameter, unset.
pub fn schema() -> Result<Value, String> {
    let mut finishes = Vec::new();
    for g in machinability::finish::grades()? {
        let standard = (g.ra_um - machinability::finish::STANDARD_UM).abs() < 1e-9;
        let title = format!(
            "Ra {} µm ({} µin){}",
            g.ra_um,
            g.ra_uin,
            if standard { ", standard" } else { "" }
        );
        finishes.push(json!({"const": finish_value(g.ra_um), "title": title}));
    }
    let machines: Vec<Value> = MACHINES
        .iter()
        .map(|(id, words)| json!({"const": id, "title": words}))
        .collect();
    let mut props = Map::new();
    props.insert(
        "material".into(),
        json!({"type": "string", "title": "Material", "default": machinability::material::DEFAULT,
               "oneOf": crate::options::material_choices()?}),
    );
    props.insert(
        "machine".into(),
        json!({"type": "string", "title": "Machine", "default": DEFAULT_MACHINE, "oneOf": machines}),
    );
    props.insert(
        "finish".into(),
        json!({"type": "string", "title": "Required surface finish (whole part)",
               "default": finish_value(machinability::finish::STANDARD_UM), "oneOf": finishes}),
    );
    props.insert(
        "tool_diameter".into(),
        json!({"type": "number", "title": "Smallest tool diameter", "unit": "mm",
               "default": 2.0 * machinability::settings::DEFAULT_TOOL_MIN_RADIUS,
               "minimum": 0.01, "maximum": MAX_TOOL_DIAMETER, "x-solidcraft-section": "Tool"}),
    );
    props.insert(
        "stock".into(),
        json!({"type": "string", "title": "Stock size", "default": NO_LIMIT, "oneOf": [
            {"const": NO_LIMIT, "title": "None given"},
            {"const": GIVEN, "title": "Enter the stock size"}
        ], "x-solidcraft-section": "Stock"}),
    );
    for axis in ["x", "y", "z"] {
        props.insert(
            format!("stock_{axis}"),
            json!({"type": "number", "title": format!("Stock {}", axis.to_uppercase()),
                   "unit": "mm", "default": 0.0, "minimum": 0.0,
                   "x-solidcraft-visible-when": {"field": "stock", "eq": GIVEN}}),
        );
    }
    props.insert(
        UNSET.into(),
        json!({"type": "boolean", "title": "Remove the intent from the design (rate with the plugin settings)",
               "default": false, "x-solidcraft-section": "Remove"}),
    );
    // The title and description are the entry's (manifest::ENTRIES).
    Ok(json!({"type": "object", "additionalProperties": true, "properties": props}))
}

/// The dialog values of `intent`.
fn values(i: &Intent) -> Value {
    let mut v = json!({"material": i.material, "machine": i.machine,
                       "finish": finish_value(i.finish_ra), "tool_diameter": i.tool_diameter,
                       "stock": NO_LIMIT});
    if let Some(s) = i.stock {
        v["stock"] = json!(GIVEN);
        for (k, axis) in ["x", "y", "z"].iter().enumerate() {
            v[format!("stock_{axis}")] = json!(s[k]);
        }
    }
    v
}

/// The values **Edit intent** opens the dialog with: the design's intent, or else the plugin's
/// saved settings (`saved`, the rate dialog's values) as a first intent, so that keeping it
/// changes no result.
pub fn dialog(source: &Source, saved: &Value) -> Value {
    if let Source::Design(i) = source {
        return values(i);
    }
    let s = crate::options::settings(saved).unwrap_or_default();
    let machine = saved
        .get("directions")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|d| MACHINES.iter().any(|(id, _)| id == d))
        .unwrap_or(DEFAULT_MACHINE);
    values(&Intent {
        material: s.material,
        machine: machine.to_string(),
        finish_ra: machinability::finish::STANDARD_UM,
        tool_diameter: 2.0 * s.tool_min_radius,
        stock: s.stock,
    })
}
