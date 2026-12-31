//! The settings of a rating: the fields of the `rate` dialog, the same as the web page's
//! (material, coolant, directions, smallest tool radius, stock, machine and its travel), read
//! into the analysis settings; a machine with specs is listed first and brings its manual facts
//! (CamCraftLabs#572). The defaults are the shared library's (CamCraftLabs#261: the top
//! only and a 3 mm tool), the materials, coolants and machines its lists (CamCraftLabs#289, #290,
//! #276), so the plugin rates as the CLI and the page do (CamCraftLabs#309).
//! Provenance: our own form; the defaults and checks are the CLI's (machinability::settings).

use crate::text::{field_error, t, tf};
use machinability::Settings;
use machinability::relief;
use machinability::settings::parse_directions;
use serde_json::{Map, Value, json};

/// The panel's id; a `params` object whose `panel` is this is a click in the panel.
pub const PANEL: &str = "machinability";

/// The dialog fields; [`rate_schema`] has their order in the dialog. `language` is the user's language
/// (CamCraftLabs#1504), `vise_width` the vise the ways to hold check the part against
/// (CamCraftLabs#1084), and `own` and `prototype` are for another way to make the part
/// (CamCraftLabs#1296). The dialog's `requirement` field is not a setting: it is kept in the design
/// (requirement.rs), so it is not in this list.
pub const FIELDS: [&str; 18] = [
    "material",
    "coolant",
    "directions",
    "hardened",
    "language",
    "own",
    "prototype",
    "tool_min_radius",
    "stock",
    "stock_x",
    "stock_y",
    "stock_z",
    "travel",
    "travel_x",
    "travel_y",
    "travel_z",
    "verbose",
    "vise_width",
];
/// `stock` and `travel` say "no limit" in words: SolidCraft 0.60.2 dialogs have no placeholder
/// text for an empty number field (its `docs/plugins.md` lists the field annotations).
pub const NO_LIMIT: &str = "none";
/// The `travel` (machine) choice that shows the three travel fields.
pub const CUSTOM: &str = "custom";
/// The `coolant` choice that takes the picked machine's coolant, else flood.
pub const AS_MACHINE: &str = "machine";

/// True when the **Debug** setting (`verbose`) asks for each run's memory line in SolidCraft's
/// log (CamCraftLabs#309: not in the user's Messages otherwise).
pub fn verbose(values: &Value) -> bool {
    values
        .get("verbose")
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

/// True when `params` is the event of a click in the plugin's panel (a button or a table row),
/// not the values of the dialog.
pub fn is_panel_event(params: &Value) -> bool {
    params.get("panel").and_then(Value::as_str) == Some(PANEL)
}

/// The parameters of a run: a press in the ribbon has no `panel`. **Export report** sends an empty
/// object, and then uses the saved settings and tells the panel what went wrong, as a press in the
/// panel does. **Show jaws** sends the fields of its dialog, as a script does: its refusal goes to
/// the panel too, because the design is as it was and the reply says so (CamCraftLabs#1498).
pub fn from_ribbon(entry: &str, mut params: Value) -> Value {
    let Some(sent) = params.as_object_mut() else {
        return params;
    };
    if entry == crate::jaws::ENTRY || entry == "report-save" && sent.is_empty() {
        sent.insert("panel".into(), json!(PANEL));
        sent.insert("event".into(), json!("press"));
    }
    params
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
            .ok_or_else(|| field_error(key, t("error.number"))),
    }
}

fn flag(params: &Value, key: &str) -> Result<bool, String> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(field_error(key, t("error.true_false"))),
    }
}

/// A size of three fields (`<what>_x`, `_y`, `_z`): none when all three are 0 or left out, else
/// each must be above 0 and at most 100000 mm, as on the page. `label` is the text id of its name.
fn size(params: &Value, what: &str, label: &'static str) -> Result<Option<[f64; 3]>, String> {
    let mut v = [0.0; 3];
    for (k, axis) in ["x", "y", "z"].iter().enumerate() {
        v[k] = number(params, &format!("{what}_{axis}"))?.unwrap_or(0.0);
    }
    if v.iter().all(|x| *x == 0.0) {
        return Ok(None);
    }
    if !v.iter().all(|x| *x > 0.0 && *x <= 100_000.0) {
        return Err(field_error(t(label), t("error.size")));
    }
    Ok(Some(v))
}

/// Reads the dialog values into the analysis settings. Every field is optional: the CLI's
/// default applies. Errors name the field.
pub fn settings(params: &Value) -> Result<Settings, String> {
    let mut s = Settings::default();
    if let Some(d) = params.get("directions").and_then(Value::as_str) {
        s.directions = parse_directions(d).map_err(|e| field_error("directions", &e))?;
    }
    if let Some(r) = number(params, "tool_min_radius")? {
        if !(r > 0.0 && r <= 100.0) {
            return Err(field_error(
                "tool_min_radius",
                &tf("error.above_zero", &[("max", &100)]),
            ));
        }
        s.tool_min_radius = r;
    }
    let text = |k: &str| params.get(k).and_then(Value::as_str).map(str::trim);
    s.stock = match text("stock") {
        Some(NO_LIMIT) => None,
        _ => size(params, "stock", "size.stock")?,
    };
    // The machine picker (CamCraftLabs#276): a machine of the shared list gives its travel and,
    // where its maker says, its coolant; `custom` (or no machine field, a tool call) the fields.
    let mut machine_coolant = None;
    let mut picked = None;
    s.travel = match text("travel").or_else(|| text("machine")) {
        Some(NO_LIMIT) => None,
        None | Some("") | Some(CUSTOM) => size(params, "travel", "size.travel")?,
        Some(id) => {
            let m = machinability::machines::lookup(id).map_err(|e| field_error("machine", &e))?;
            machine_coolant = m.coolant;
            picked = Some(m.id);
            Some(m.travel_mm)
        }
    };
    // A machine with specs (CamCraftLabs#572): its manual facts, cited in the findings.
    if let Some(id) = picked {
        machinability::specs::pick(&mut s, &id).map_err(|e| field_error("machine", &e))?;
    }
    let given = match text("coolant") {
        None | Some("") | Some(AS_MACHINE) => None,
        Some(c) => Some(machinability::coolant::parse(c).map_err(|e| field_error("coolant", &e))?),
    };
    s.coolant = machinability::machines::coolant_for(machine_coolant, given);
    if let Some(m) = params.get("material").and_then(Value::as_str)
        && !m.trim().is_empty()
    {
        let (id, _) = machinability::material::lookup(m)?;
        s.material = id;
    }
    if let Some(x) = number(params, "vise_width")? {
        // The MCP does the same (CamCraftLabs#1084): the field key is the name in the error,
        // so no prose lives in this file (the plugin's text test checks that).
        s.vise_width = machinability::settings::length("vise_width", x)?;
    }
    if let Some(own) = text("own") {
        s.own = machinability::other_ways::parse_own(own).map_err(|e| field_error("own", &e))?;
    }
    s.hardened = flag(params, "hardened")?;
    s.prototype = flag(params, "prototype")?;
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
        "finding": {"type": "integer", "title": t("field.finding"),
                    "description": t("field.finding.help"),
                    "default": 0, "minimum": 0},
        "like": {"type": "integer", "title": t("field.like"),
                 "default": 0, "minimum": 0},
        "radius": {"type": "number", "title": t("field.radius"),
                   "default": 0, "minimum": 0, "maximum": 100, "unit": "mm"},
        // The corner relief (CamCraftLabs#1285), in the words of the CLI and the MCP tool.
        "shape": {"type": "string", "title": t("field.shape"), "default": relief::ROUND, "oneOf": [
            {"const": relief::ROUND, "title": t("choice.shape.round")},
            {"const": relief::Shape::Diagonal.id(), "title": t("choice.shape.diagonal")},
            {"const": relief::Shape::Side.id(), "title": t("choice.shape.side")}
        ]},
        "wall": {"type": "string", "title": t("field.wall"), "default": "",
                 "description": t("field.wall.help"),
                 "x-solidcraft-visible-when": {"field": "shape", "eq": relief::Shape::Side.id()}}
    }})
}

/// The `rate` entry's input schema: the dialog. `additionalProperties` lets the panel's
/// **Check part** button send its click event to the same entry.
pub fn rate_schema() -> Result<Value, String> {
    let length = |title: &str, default: f64, minimum: f64| json!({"type": "number", "title": title, "default": default, "minimum": minimum, "unit": "mm"});
    let materials: Vec<Value> = machinability::material::ids()?
        .into_iter()
        .map(|id| {
            let name = machinability::material::lookup(&id).map_or(id.clone(), |(_, m)| m.name);
            json!({"const": id, "title": name})
        })
        .collect();
    let mut coolants = vec![json!({"const": AS_MACHINE, "title": t("choice.coolant.machine")})];
    coolants.extend(
        machinability::coolant::ALL
            .iter()
            .map(|c| json!({"const": c.id(), "title": c.label()})),
    );
    let mut machines = vec![
        json!({"const": NO_LIMIT, "title": t("choice.no_limit")}),
        json!({"const": CUSTOM, "title": t("choice.travel.custom")}),
    ];
    // The machines with specs first, marked (CamCraftLabs#572): their limits come from the
    // operator manual and the findings cite its page.
    let specs = machinability::specs::all()?;
    let has = |id: &str| specs.iter().any(|s| s.id == id);
    let mut listed = machinability::machines::all()?;
    listed.sort_by_key(|m| !has(&m.id));
    machines.extend(listed.iter().map(|m| {
        let travel = machinability::machines::travel_text(m);
        let mut title = format!("{} {} ({travel})", m.maker, m.model);
        if has(&m.id) {
            title = tf("choice.travel.specs", &[("machine", &title)]);
        }
        json!({"const": m.id, "title": title})
    }));
    let mut props = Map::new();
    // The fields stand in the order of the work (CamCraftLabs#1505): what to make first, then one
    // section after another, each heading once. SolidCraft draws a heading above every field that
    // has `x-solidcraft-section`, so only the first field of a section, which always shows, has it.
    // The root's `x-solidcraft-field-order` keeps that order in SolidCraft's dialog, and the
    // serde_json `preserve_order` feature keeps it in the manifest.
    props.insert(
        "material".into(),
        json!({"type": "string", "title": t("field.material"), "default": machinability::material::DEFAULT,
               "oneOf": materials}),
    );
    props.insert(
        "coolant".into(),
        json!({"type": "string", "title": t("field.coolant"), "default": AS_MACHINE, "oneOf": coolants}),
    );
    // The shared default first: the top only (CamCraftLabs#261).
    props.insert(
        "directions".into(),
        json!({"type": "string", "title": t("field.directions"), "default": "3axis", "oneOf": [
            {"const": "3axis", "title": t("choice.directions.top")},
            {"const": "6", "title": t("choice.directions.six")},
            {"const": "3+2", "title": t("choice.directions.six_tilted")}
        ]}),
    );
    // The part's own ways (CamCraftLabs#1296) and the vise of the ways to hold (CamCraftLabs#1084):
    // they have no heading of their own, so they stand before the first section.
    props.insert(
        "hardened".into(),
        json!({"type": "boolean", "title": t("field.hardened"),
               "default": false}),
    );
    props.insert(
        "own".into(),
        json!({"type": "string", "title": t("field.own"), "default": "",
               "description": tf("field.own.help", &[
                   ("words", &machinability::other_ways::OWN.join(", "))])}),
    );
    props.insert(
        "prototype".into(),
        json!({"type": "boolean", "title": t("field.prototype"), "default": false}),
    );
    let mut vise = length(
        t("field.vise_width"),
        machinability::settings::DEFAULT_VISE_WIDTH,
        1.0,
    );
    vise["description"] = json!(t("field.vise_width.help"));
    props.insert("vise_width".into(), vise);
    // The user's language (CamCraftLabs#1504): the panel, the refusals and the findings in it
    // after the next press. The labels of plugin.json (the ribbon, the menu, the dialog titles)
    // stay English: they are made when the package is built. The Settings say that the languages
    // beside English are machine translated and no native speaker has reviewed them, and drop the
    // sentence when every language was reviewed (CamCraftLabs#1633).
    let offered: Vec<&str> = crate::text::LANGUAGES.iter().map(|(tag, _)| *tag).collect();
    let mut language = json!({"type": "string", "title": t("field.language"), "default": "en",
                             "oneOf": crate::text::language_choices()});
    if let Some(notice) = plugin_panel::notice::field_notice(&offered, crate::text::REVIEWED) {
        language["description"] = json!(notice);
    }
    props.insert("language".into(), language);
    // The design's pass/fail requirement (CamCraftLabs#398): kept in the design, not with the
    // settings above, so an empty field keeps the design's line and `none` removes it.
    props.insert(
        crate::requirement::KEY.into(),
        json!({"type": "string", "title": t("field.requirement"),
               "description": tf("field.requirement.help",
                   &[("example", &crate::requirement::EXAMPLE), ("clear", &crate::requirement::CLEAR)]),
               "default": "", "x-solidcraft-section": t("section.requirement")}),
    );
    let mut radius = length(
        t("field.tool_min_radius"),
        machinability::settings::DEFAULT_TOOL_MIN_RADIUS,
        0.01,
    );
    radius["x-solidcraft-section"] = json!(t("section.tool"));
    props.insert("tool_min_radius".into(), radius);
    props.insert(
        "stock".into(),
        json!({"type": "string", "title": t("field.stock"), "default": NO_LIMIT, "oneOf": [
            {"const": NO_LIMIT, "title": t("choice.no_limit")},
            {"const": "given", "title": t("choice.stock.given")}
        ], "x-solidcraft-section": t("section.stock")}),
    );
    for axis in ["x", "y", "z"] {
        let mut f = length(
            &tf("field.stock.axis", &[("axis", &axis.to_uppercase())]),
            0.0,
            0.0,
        );
        f["x-solidcraft-visible-when"] = json!({"field": "stock", "eq": "given"});
        props.insert(format!("stock_{axis}"), f);
    }
    props.insert(
        "travel".into(),
        json!({"type": "string", "title": t("field.machine"), "default": NO_LIMIT,
               "description": t("field.machine.help"),
               "oneOf": machines, "x-solidcraft-section": t("section.travel")}),
    );
    for axis in ["x", "y", "z"] {
        let mut f = length(
            &tf("field.travel.axis", &[("axis", &axis.to_uppercase())]),
            0.0,
            0.0,
        );
        f["x-solidcraft-visible-when"] = json!({"field": "travel", "eq": CUSTOM});
        props.insert(format!("travel_{axis}"), f);
    }
    props.insert(
        "verbose".into(),
        json!({"type": "boolean", "title": t("field.verbose"),
               "default": false, "x-solidcraft-section": t("section.log")}),
    );
    Ok(
        // The title and description are the entry's (manifest::ENTRIES).
        json!({"type": "object", "additionalProperties": true,
               "x-solidcraft-field-order": "declared", "properties": props}),
    )
}
