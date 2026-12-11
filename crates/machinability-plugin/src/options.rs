//! The settings of a rating: the fields of the `rate` dialog, the same as the web page's
//! (material, directions, smallest tool radius, stock, travel), read into the analysis settings.
//! Provenance: our own form; the defaults and checks are the CLI's (machinability::settings).

use machinability::Settings;
use machinability::settings::parse_directions;
use serde_json::{Map, Value, json};

/// The panel's id; a `params` object whose `panel` is this is a click in the panel.
pub const PANEL: &str = "machinability";

/// The dialog fields. SolidCraft draws them in the schema's key order, which is alphabetical
/// (see `rate_schema`).
pub const FIELDS: [&str; 9] = [
    "material",
    "directions",
    "tool_min_radius",
    "stock_x",
    "stock_y",
    "stock_z",
    "travel_x",
    "travel_y",
    "travel_z",
];

/// True when `params` is the event of a click in the plugin's panel (a button or a table row),
/// not the values of the dialog.
pub fn is_panel_event(params: &Value) -> bool {
    params.get("panel").and_then(Value::as_str) == Some(PANEL)
}

/// The dialog values in `params`, without anything else the host may add: what is kept as the
/// user's settings and shown again by **Settings**.
pub fn dialog_values(params: &Value) -> Value {
    let mut out = Map::new();
    for key in FIELDS {
        if let Some(v) = params.get(key).filter(|v| !v.is_null()) {
            out.insert(key.to_string(), v.clone());
        }
    }
    Value::Object(out)
}

/// The settings to save after a rating: the dialog's values, or `None` when the call gave no
/// setting at all (a script or MCP call with `{}`), so such a call does not reset what the user
/// chose in the dialog. A panel click rates with the saved settings and saves nothing.
pub fn settings_to_save(params: &Value) -> Option<Value> {
    if is_panel_event(params) {
        return None;
    }
    let values = dialog_values(params);
    values
        .as_object()
        .is_some_and(|m| !m.is_empty())
        .then_some(values)
}

/// The design token a `design.changed` event carries, or `None` when it has none (absent or
/// `null`): the caller then asks the host for the current token.
pub fn event_design(params: &Value) -> Option<Value> {
    params.get("design").filter(|v| !v.is_null()).cloned()
}

fn number(params: &Value, key: &str) -> Result<Option<f64>, String> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_f64()
            .filter(|x| x.is_finite())
            .map(Some)
            .ok_or(format!("{key}: give a number")),
    }
}

/// A size of three fields (`<what>_x`, `_y`, `_z`): none when all three are 0 or left out, else
/// each must be above 0 and at most 100000 mm, as on the page.
fn size(params: &Value, what: &str, label: &str) -> Result<Option<[f64; 3]>, String> {
    let mut v = [0.0; 3];
    for (k, axis) in ["x", "y", "z"].iter().enumerate() {
        v[k] = number(params, &format!("{what}_{axis}"))?.unwrap_or(0.0);
    }
    if v.iter().all(|x| *x == 0.0) {
        return Ok(None);
    }
    if !v.iter().all(|x| *x > 0.0 && *x <= 100_000.0) {
        return Err(format!(
            "{label}: give X, Y and Z above 0 and at most 100000 mm, or all three 0 for none"
        ));
    }
    Ok(Some(v))
}

/// Reads the dialog values into the analysis settings. Every field is optional: the CLI's
/// default applies. Errors name the field.
pub fn settings(params: &Value) -> Result<Settings, String> {
    let mut s = Settings::default();
    if let Some(d) = params.get("directions").and_then(Value::as_str) {
        s.directions = parse_directions(d).map_err(|e| format!("directions: {e}"))?;
    }
    if let Some(r) = number(params, "tool_min_radius")? {
        if !(r > 0.0 && r <= 100.0) {
            return Err("tool_min_radius: give a number above 0 and at most 100 mm".into());
        }
        s.tool_min_radius = r;
    }
    s.stock = size(params, "stock", "stock")?;
    s.travel = size(params, "travel", "machine travel")?;
    if let Some(m) = params.get("material").and_then(Value::as_str)
        && !m.trim().is_empty()
    {
        let (id, _) = machinability::material::lookup(m)?;
        s.material = id;
    }
    Ok(s)
}

/// The settings of a fix: the saved rating settings, with any rating field `params` gives on
/// top (a tool call may pass `tool_min_radius`, say).
pub fn merged(saved: &Value, params: &Value) -> Value {
    let mut out = dialog_values(saved);
    if let (Some(o), Value::Object(p)) = (out.as_object_mut(), dialog_values(params)) {
        o.extend(p);
    }
    out
}

/// The `fix` entry's input schema (CamCraftLabs#264): which MACH-SHARP-CORNER findings to round,
/// and the radius. 0 means "not given" in each field, so the dialog's defaults round every
/// sharp inside corner with 1.3 x the smallest tool radius. Rating fields (as in `rate`) may
/// be given too (`additionalProperties`); the rest come from the last rating's settings.
pub fn fix_schema() -> Value {
    // The title and description are the entry's (manifest::ENTRIES).
    json!({"type": "object", "additionalProperties": true,
    "properties": {
        "finding": {"type": "integer", "title": "Only finding number (0 = every one)",
                    "default": 0, "minimum": 0},
        "like": {"type": "integer", "title": "Every finding like number (0 = off)",
                 "default": 0, "minimum": 0},
        "radius": {"type": "number", "title": "Radius (0 = 1.3 x smallest tool radius)",
                   "default": 0, "minimum": 0, "maximum": 100, "unit": "mm"}
    }})
}

/// The `rate` entry's input schema: the dialog. `additionalProperties` lets the panel's
/// **Rate again** button send its click event to the same entry.
pub fn rate_schema() -> Result<Value, String> {
    let materials = machinability::material::ids()?;
    let length = |title: &str, default: f64, minimum: f64| json!({"type": "number", "title": title, "default": default, "minimum": minimum, "unit": "mm"});
    // The dialog draws the fields in the order of their keys (directions, material, stock_*,
    // tool_min_radius, travel_*); the headings are placed for that order.
    let mut props = Map::new();
    props.insert(
        "material".into(),
        json!({"type": "string", "title": "Material", "default": machinability::material::DEFAULT,
               "enum": materials}),
    );
    props.insert(
        "directions".into(),
        json!({"type": "string", "title": "Tool directions", "default": "6", "oneOf": [
            {"const": "6", "title": "Six sides (+X -X +Y -Y +Z -Z)"},
            {"const": "3axis", "title": "Top only (+Z)"},
            {"const": "3+2", "title": "Six sides and the 45 degree directions (3+2)"}
        ]}),
    );
    let mut radius = length("Smallest tool radius", 1.0, 0.01);
    radius["x-solidcraft-section"] = json!("Tool");
    props.insert("tool_min_radius".into(), radius);
    for (what, title, section) in [
        ("stock", "Stock", "Stock (0 = no limit)"),
        ("travel", "Travel", "Machine travel (0 = no limit)"),
    ] {
        for (k, axis) in ["x", "y", "z"].iter().enumerate() {
            let mut f = length(&format!("{title} {}", axis.to_uppercase()), 0.0, 0.0);
            if k == 0 {
                f["x-solidcraft-section"] = json!(section);
            }
            props.insert(format!("{what}_{axis}"), f);
        }
    }
    Ok(
        // The title and description are the entry's (manifest::ENTRIES).
        json!({"type": "object", "additionalProperties": true, "properties": props}),
    )
}
