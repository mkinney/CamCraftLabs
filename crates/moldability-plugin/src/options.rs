//! The settings of a check: the fields of the `check` dialog, the same as the options of
//! `mold check` (docs/mold.md): process, material, pull direction, parting plane, texture,
//! cosmetic faces, side actions and flow leaders; and the machine and gate type that **Make
//! mold** sizes an injection mold for (`mold make --machine`/`--gate`, CamCraftLabs#576, #577).
//! The defaults are the CLI's (`mold::Settings::default()`: injection, PP, pull +Z, the parting
//! plane at the lowest point, no texture, no side action), so the plugin checks as the CLI does.
//! Provenance: our own form; the defaults and checks are the CLI's (mold::settings).

use crate::{hinge, pick};
use machinability::geom::V;
use mold::Settings;
use serde_json::{Map, Value, json};

/// The panel's id; a `params` object whose `panel` is this is a click in the panel.
pub const PANEL: &str = "moldability";

/// The dialog fields, in the order SolidCraft draws them (it draws optional fields in the order
/// of their keys, and this crate's JSON keeps keys sorted): cosmetic_faces, flow_leaders, gate,
/// gate_at, hardness, hinge, hinge_faces, machine, material, parting, process, pull, pull_pick,
/// pull_xyz, side_actions, snap_arms, texture_depth, texture_faces, threads.
pub const FIELDS: [&str; 19] = [
    "process",
    "material",
    "machine",
    "gate",
    "gate_at",
    "hinge",
    "hinge_faces",
    "pull",
    "pull_pick",
    "pull_xyz",
    "parting",
    "hardness",
    "side_actions",
    "snap_arms",
    "flow_leaders",
    "texture_depth",
    "texture_faces",
    "cosmetic_faces",
    "threads",
];
/// The `parting` value that means "the lowest point of the part along the pull" (the CLI's
/// default). SolidCraft 0.60.2 dialogs have no empty number field, so a negative height is
/// taken as "not given"; a real plane below zero is given with the CLI.
pub const PARTING_LOWEST: f64 = -1.0;
/// The pull directions of the dialog's list that are axes, as `mold check --pull` takes them;
/// the list also offers a picked face or edge and typed x,y,z (CamCraftLabs#570).
pub const PULLS: [(&str, &str); 6] = [
    ("+z", "+Z (up)"),
    ("-z", "-Z (down)"),
    ("+y", "+Y"),
    ("-y", "-Y"),
    ("+x", "+X"),
    ("-x", "-X"),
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
            .ok_or(format!("{key}: give a number")),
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
        (Some(pick::PICK), _) => Err("pull_pick: pick one flat face or straight edge".into()),
        (Some(pick::XYZ) | None, Some(t)) => mold::settings::parse_pull(t)
            .map(Some)
            .map_err(|e| format!("pull_xyz: {e}")),
        (Some(pick::XYZ), None) => Err("pull_xyz: type the pull direction as x,y,z".into()),
        (Some(_), Some(_)) => Err("pull_xyz: set pull to `xyz` (or leave pull out)".into()),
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
            .map_err(|e| format!("material: {e}"))?;
    s.process = process;
    s.material = material;
    s.pull = pull(params)?.unwrap_or(s.pull);
    if let Some(h) = number(params, "parting")? {
        // Below zero: the lowest point of the part (see PARTING_LOWEST).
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
        let faces = v.as_str().ok_or("cosmetic_faces: give face ids as F3,F7")?;
        if !faces.trim().is_empty() {
            s.cosmetic_faces =
                mold::settings::parse_faces(faces).map_err(|e| format!("cosmetic_faces: {e}"))?;
        }
    }
    if let Some(t) = text(params, "side_actions") {
        s.side_actions = mold::settings::parse_side_actions(t)?;
    }
    // Hardness in Shore A (CamCraftLabs#619): 0 is "not given", as for the texture depth.
    if let Some(h) = number(params, "hardness")?
        && h != 0.0
    {
        if !mold::rubber::is_rubber(&s.process) {
            return Err("hardness: it applies to the rubber process only (set it to 0)".into());
        }
        s.hardness = Some(mold::rubber::valid_hardness(h)?);
    }
    if let Some(t) = text(params, "snap_arms") {
        s.snap_arms = mold::settings::parse_snap_arms(t)?;
    }
    if let Some(t) = text(params, "gate_at") {
        s.gates = t
            .split(';')
            .filter(|p| !p.trim().is_empty())
            .map(|p| mold::settings::parse_point(p).map_err(|e| format!("gate_at: {e}")))
            .collect::<Result<_, _>>()?;
    }
    if let Some(t) = text(params, "threads") {
        s.threads = mold::thread::parse_threads(t).map_err(|e| format!("threads: {e}"))?;
    }
    if let Some(t) = text(params, "flow_leaders") {
        s.flow_leaders =
            mold::settings::parse_faces(t).map_err(|e| format!("flow_leaders: {e}"))?;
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

/// The gate types of the dialog, as `(id, title)`: the names `mold make --gate` takes.
pub const GATES: [(&str, &str); 5] = [
    ("edge", "Edge gate (default)"),
    ("fan", "Fan gate"),
    ("tab", "Tab gate"),
    ("tunnel", "Tunnel (submarine) gate"),
    ("pin", "Pin gate (three-plate mold)"),
];

/// The injection machines of data/mold/machines.json, as `(id, title)`.
pub fn machines() -> Result<Vec<(String, String)>, String> {
    let table = mold::data::machines()?;
    Ok(table
        .rows
        .iter()
        .filter(|(_, r)| r.kind == "machine")
        .map(|(id, _)| (id.clone(), name_of(&table, id)))
        .collect())
}

/// The materials of the dialog: the plastics of injection (those of rotational molding marked),
/// then the metals of each casting process, each once, then the rubber of the rubber process,
/// as `(id, title)`.
pub fn materials() -> Result<Vec<(String, String)>, String> {
    let table = mold::data::materials()?;
    let mut out: Vec<(String, String)> = Vec::new();
    let roto = mold::rotational::materials()?;
    for id in mold::material::ids(&table) {
        let also = if roto.contains(&id) {
            ", rotational"
        } else {
            ""
        };
        out.push((
            id.clone(),
            format!("{} (injection{also})", name_of(&table, &id)),
        ));
    }
    for p in mold::cast::CASTING {
        for id in mold::cast::metals(p)? {
            if !out.iter().any(|(have, _)| *have == id) {
                out.push((id.clone(), format!("{} (casting)", name_of(&table, &id))));
            }
        }
    }
    for id in mold::rubber::materials_of()? {
        out.push((id.clone(), format!("{} (rubber)", name_of(&table, &id))));
    }
    Ok(out)
}

fn name_of(table: &mold::data::Table, id: &str) -> String {
    table
        .rows
        .get(id)
        .map(|r| r.name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| id.to_string())
}

/// The `check` entry's input schema: the dialog. `additionalProperties` lets the panel's
/// **Check again** button send its click event to the same entry.
pub fn check_schema() -> Result<Value, String> {
    let mut processes = vec![json!({"const": "injection", "title": "Injection molding"})];
    processes.extend(
        mold::cast::CASTING
            .iter()
            .map(|p| json!({"const": p, "title": format!("Gravity casting: {p}")})),
    );
    processes.push(json!({"const": mold::rotational::PROCESS,
                          "title": "Rotational molding (hollow parts, HDPE or LDPE)"}));
    processes.push(json!({"const": mold::rubber::PROCESS,
                          "title": "Molded rubber (seals, grommets, lip seals)"}));
    let materials: Vec<Value> = materials()?
        .into_iter()
        .map(|(id, title)| json!({"const": id, "title": title}))
        .collect();
    let pulls: Vec<Value> = PULLS
        .iter()
        .map(|(id, title)| json!({"const": id, "title": title}))
        .chain([
            json!({"const": pick::PICK, "title": "From a picked face or edge"}),
            json!({"const": pick::XYZ, "title": "Typed x,y,z"}),
        ])
        .collect();
    let machines: Vec<Value> = [json!({"const": "", "title": "None chosen"})]
        .into_iter()
        .chain(
            machines()?
                .into_iter()
                .map(|(id, title)| json!({"const": id, "title": title})),
        )
        .collect();
    let mut props = Map::new();
    props.insert(
        "process".into(),
        json!({"type": "string", "title": "Process", "default": "injection", "oneOf": processes}),
    );
    props.insert(
        "material".into(),
        json!({"type": "string", "title": "Material (a plastic for injection, HDPE or LDPE for rotational molding, a metal the casting process takes, rubber for rubber)",
               "default": mold::material::DEFAULT, "oneOf": materials}),
    );
    props.insert(
        "pull".into(),
        json!({"type": "string", "title": "Pull direction (the way the moving half leaves the part)",
               "default": "+z", "oneOf": pulls}),
    );
    props.insert(
        "pull_pick".into(),
        json!({"type": "array", "title": "Flat face (its normal) or straight edge", "maxItems": 1,
               "x-solidcraft-selection": {"version": 1, "accept": ["face", "edge"]},
               "x-solidcraft-visible-when": {"field": "pull", "eq": pick::PICK}}),
    );
    props.insert(
        "pull_xyz".into(),
        json!({"type": "string", "title": "Pull direction as x,y,z", "default": "",
               "x-solidcraft-visible-when": {"field": "pull", "eq": pick::XYZ}}),
    );
    props.insert(
        "parting".into(),
        json!({"type": "number", "title": "Parting plane height along the pull (-1 = lowest point of the part)",
               "default": PARTING_LOWEST, "unit": "mm", "x-solidcraft-section": "Parting plane"}),
    );
    props.insert(
        "machine".into(),
        json!({"type": "string", "title": "Injection machine (Make mold sizes the mold for it)",
               "default": "", "oneOf": machines, "x-solidcraft-section": "Mold"}),
    );
    let gates: Vec<Value> = GATES
        .iter()
        .map(|(id, title)| json!({"const": id, "title": title}))
        .collect();
    props.insert(
        "gate".into(),
        json!({"type": "string", "title": "Gate type of an injection mold (Make mold)",
               "default": "edge", "oneOf": gates, "x-solidcraft-section": "Mold"}),
    );
    props.insert(
        "gate_at".into(),
        json!({"type": "string", "title": "Gate points for the hinge check and the weld-line hints, as x,y,z or x,y,z;x,y,z in mm (empty = the suggested gate, hints only)",
               "default": "", "x-solidcraft-section": "Living hinge"}),
    );
    props.insert(
        "hinge".into(),
        json!({"type": "string", "title": "Living hinge (a thin web that bends)", "default": hinge::NONE,
               "oneOf": [{"const": hinge::NONE, "title": "None"},
                         {"const": hinge::PICK, "title": "Picked faces"}],
               "x-solidcraft-section": "Living hinge"}),
    );
    props.insert(
        "hinge_faces".into(),
        json!({"type": "array", "title": "Flat face of the thin web, one for each hinge",
               "x-solidcraft-selection": {"version": 1, "accept": ["face"]},
               "x-solidcraft-visible-when": {"field": "hinge", "eq": hinge::PICK},
               "x-solidcraft-section": "Living hinge"}),
    );
    props.insert(
        "hardness".into(),
        json!({"type": "number", "title": "Hardness in Shore A (rubber only; 0 = not given)", "default": 0,
               "minimum": 0, "maximum": 100, "x-solidcraft-section": "Rubber"}),
    );
    props.insert(
        "side_actions".into(),
        json!({"type": "string", "title": "Side actions: the ways slides leave the part, across the pull, as +y or +y;-x (empty = none)",
               "default": "", "x-solidcraft-section": "Side actions"}),
    );
    props.insert(
        "snap_arms".into(),
        json!({"type": "string", "title": "Snap-fit arms: the faces of each straight arm, as F3,F4,F5 or F3,F4;F9,F10 (empty = none)",
               "default": "", "x-solidcraft-section": "Snap-fit arms"}),
    );
    props.insert(
        "flow_leaders".into(),
        json!({"type": "string", "title": "Flow-leader faces, as F3,F7: thicker channels from the gate, left out of the wall variation (empty = none)",
               "default": "", "x-solidcraft-section": "Walls"}),
    );
    props.insert(
        "texture_depth".into(),
        json!({"type": "number", "title": "Texture depth (0 = no texture)", "default": 0,
               "minimum": 0, "unit": "mm", "x-solidcraft-section": "Texture"}),
    );
    props.insert(
        "texture_faces".into(),
        json!({"type": "string", "title": "Textured faces, as F3,F7 (empty = every face)",
               "default": "", "x-solidcraft-section": "Texture"}),
    );
    props.insert(
        "cosmetic_faces".into(),
        json!({"type": "string", "title": "Cosmetic (show) faces, as F0,F7 (empty = none)",
               "default": "", "x-solidcraft-section": "Surface finish"}),
    );
    props.insert(
        "threads".into(),
        json!({"type": "string", "title": "Molded threads: the cylinder face and the pitch in mm, as F8:1.5 or F3:3;F9:0.5 (empty = none)",
               "default": "", "x-solidcraft-section": "Threads"}),
    );
    Ok(json!({"type": "object", "additionalProperties": true, "properties": props}))
}
