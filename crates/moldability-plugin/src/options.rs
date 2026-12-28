//! The settings of a check: the fields of the `check` dialog, the same as the options of
//! `mold check` (docs/mold.md): process, material, pull direction, parting plane and its
//! shut-off faces, texture, cosmetic faces, side actions and flow leaders; and the machine and
//! gate type that **Make mold** sizes an injection mold for (`mold make --machine`/`--gate`,
//! CamCraftLabs#576, #577).
//! The defaults are the CLI's (`mold::Settings::default()`: injection, PP, pull +Z, the parting
//! plane at the lowest point, no texture, no side action), so the plugin checks as the CLI does.
//! Provenance: our own form; the defaults and checks are the CLI's (mold::settings).

pub use crate::choices::{machines, materials};
pub use crate::dialog::check_schema;
use crate::pick;
use crate::text::{field_error, t, tf};
use machinability::geom::V;
use mold::Settings;
use serde_json::{Map, Value, json};

/// The panel's id; a `params` object whose `panel` is this is a click in the panel.
pub const PANEL: &str = "moldability";

/// The user storage key of the chosen language: the tag as one small JSON string, so that
/// the `design.changed` listener reads it on its fixed fuel (CamCraftLabs#1504). The component
/// writes it wherever it writes the settings.
pub const LANGUAGE_KEY: &str = "language";

/// True when `tag` is a language the Settings offer: English or one of
/// [`crate::text::LANGUAGES`] (CamCraftLabs#1504).
pub fn known_language(tag: &str) -> bool {
    tag == "en" || crate::text::LANGUAGES.iter().any(|(t, _)| *t == tag)
}

/// The dialog fields, in the order SolidCraft draws them (it draws optional fields in the order
/// of their keys, and this crate's JSON keeps keys sorted): cosmetic_faces, flow_leaders, gate,
/// gate_at, hardness, hinge, hinge_faces, language (the user's language, CamCraftLabs#1504),
/// machine, material, measured_ratio, parting, process, pull, pull_pick, pull_xyz, shutoff_faces,
/// side_actions, snap_arms, texture_depth, texture_faces, threads.
pub const FIELDS: [&str; 22] = [
    "language",
    "process",
    "material",
    "machine",
    "gate",
    "measured_ratio",
    "gate_at",
    "hinge",
    "hinge_faces",
    "pull",
    "pull_pick",
    "pull_xyz",
    "parting",
    "shutoff_faces",
    "hardness",
    "side_actions",
    "snap_arms",
    "flow_leaders",
    "texture_depth",
    "texture_faces",
    "cosmetic_faces",
    "threads",
];
/// The `parting` value that means "the lowest point of the part along the pull, or for injection
/// the top of a rounded lower edge" (the CLI's default). SolidCraft 0.60.2 dialogs have no empty
/// number field, so a negative height is taken as "not given"; a real plane below zero is given
/// with the CLI.
pub const PARTING_LOWEST: f64 = -1.0;
/// The pull directions of the dialog's list that are axes, as `mold check --pull` takes them;
/// the list also offers a picked face or edge and typed x,y,z (CamCraftLabs#570). Each with the
/// text id of its title.
pub const PULLS: [(&str, &str); 6] = [
    ("+z", "choice.pull.z_plus"),
    ("-z", "choice.pull.z_minus"),
    ("+y", "choice.pull.y_plus"),
    ("-y", "choice.pull.y_minus"),
    ("+x", "choice.pull.x_plus"),
    ("-x", "choice.pull.x_minus"),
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

/// The settings to save after a check: the dialog's values, or `None` when the call gave no
/// setting at all (a script or MCP call with `{}`) or came from the panel, so such a call does
/// not reset what the user chose in the dialog.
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

fn number(params: &Value, key: &str) -> Result<Option<f64>, String> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_f64()
            .filter(|x| x.is_finite())
            .map(Some)
            .ok_or_else(|| tf("error.number", &[("field", &key)])),
    }
}

fn text<'a>(params: &'a Value, key: &str) -> Option<&'a str> {
    params
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|t| !t.is_empty())
}

/// The pull of `params`: an axis of `pull`, or `pull_xyz` when `pull` is `xyz` or left out. A
/// pick is resolved before this (pick.rs).
fn pull(params: &Value) -> Result<Option<V>, String> {
    let (chosen, typed) = (text(params, "pull"), text(params, "pull_xyz"));
    match (chosen, typed) {
        (Some(pick::PICK), _) => Err(t("error.pull_pick.which").into()),
        (Some(pick::XYZ) | None, Some(t)) => mold::settings::parse_pull(t)
            .map(Some)
            .map_err(|e| field_error("pull_xyz", &e)),
        (Some(pick::XYZ), None) => Err(t("error.pull_xyz.empty").into()),
        (Some(_), Some(_)) => Err(t("error.pull_xyz.unused").into()),
        (Some(p), None) => mold::settings::parse_pull(p).map(Some),
        (None, None) => Ok(None),
    }
}

/// Reads the dialog values into the check settings. Every field is optional: the CLI's default
/// applies. Errors name the field. The marked hinges are not in them: they need the part
/// (hinge.rs).
pub fn settings(params: &Value) -> Result<Settings, String> {
    let mut s = Settings::default();
    let (process, material) =
        mold::settings::process_and_material(text(params, "process"), text(params, "material"))
            .map_err(|e| field_error("material", &e))?;
    s.process = process;
    s.material = material;
    s.pull = pull(params)?.unwrap_or(s.pull);
    if let Some(h) = number(params, "parting")? {
        // Below zero: the default plane (see PARTING_LOWEST).
        s.parting = (h >= 0.0).then_some(h);
    }
    if let Some(d) = number(params, "texture_depth")?
        && d > 0.0
    {
        let faces = text(params, "texture_faces").unwrap_or("");
        let given = if faces.is_empty() {
            format!("{d}")
        } else {
            format!("{d}:{faces}")
        };
        let (depth, ids) = mold::settings::parse_texture(&given)?;
        s.texture_depth = Some(depth);
        s.texture_faces = ids;
    }
    if let Some(v) = params.get("cosmetic_faces").filter(|v| !v.is_null()) {
        let faces = v.as_str().ok_or(t("error.cosmetic_faces"))?;
        if !faces.trim().is_empty() {
            s.cosmetic_faces = mold::settings::parse_faces(faces)
                .map_err(|e| field_error("cosmetic_faces", &e))?;
        }
    }
    if let Some(t) = text(params, "side_actions") {
        s.side_actions = mold::settings::parse_side_actions(t)?;
    }
    if let Some(t) = text(params, "shutoff_faces") {
        s.shutoff_faces =
            mold::settings::parse_faces(t).map_err(|e| field_error("shutoff_faces", &e))?;
    }
    // Hardness in Shore A (CamCraftLabs#619): 0 is "not given", as for the texture depth.
    if let Some(h) = number(params, "hardness")?
        && h != 0.0
    {
        if !mold::rubber::is_rubber(&s.process) {
            return Err(t("error.hardness.process").into());
        }
        s.hardness = Some(mold::rubber::valid_hardness(h)?);
    }
    // The ratio of the user's own test shot (CamCraftLabs#1471): 0 is "not measured".
    s.measured_ratio = number(params, "measured_ratio")?.filter(|r| *r != 0.0);
    if let Some(t) = text(params, "snap_arms") {
        s.snap_arms = mold::settings::parse_snap_arms(t)?;
    }
    if let Some(t) = text(params, "gate_at") {
        s.gates = t
            .split(';')
            .filter(|p| !p.trim().is_empty())
            .map(|p| mold::settings::parse_point(p).map_err(|e| field_error("gate_at", &e)))
            .collect::<Result<_, _>>()?;
    }
    if let Some(t) = text(params, "threads") {
        s.threads = mold::thread::parse_threads(t).map_err(|e| field_error("threads", &e))?;
    }
    if let Some(t) = text(params, "flow_leaders") {
        s.flow_leaders =
            mold::settings::parse_faces(t).map_err(|e| field_error("flow_leaders", &e))?;
    }
    Ok(s)
}

/// The injection machine of the values, for **Make mold**; none when it is not chosen.
pub fn machine(params: &Value) -> Option<&str> {
    text(params, "machine")
}

/// The gate type for **Make mold** (`mold make --gate`, CamCraftLabs#577); none: the edge gate.
pub fn gate(params: &Value) -> Option<&str> {
    text(params, "gate")
}

/// The gate types of the dialog, as `(id, text id of the title)`: the names that
/// `mold make --gate` takes.
pub const GATES: [(&str, &str); 5] = [
    ("edge", "choice.gate.edge"),
    ("fan", "choice.gate.fan"),
    ("tab", "choice.gate.tab"),
    ("tunnel", "choice.gate.tunnel"),
    ("pin", "choice.gate.pin"),
];

/// The parameters of a run: a press in the ribbon sends an empty object, and then **Export report**
/// uses the saved settings and tells the panel what went wrong, as a press in the panel does.
pub fn from_ribbon(entry: &str, params: Value) -> Value {
    if entry == "export-report" && params.as_object().is_some_and(|p| p.is_empty()) {
        return json!({"panel": PANEL, "event": "press"});
    }
    params
}
