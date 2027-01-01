//! The fields of a silicone mold in the `check` dialog (CamCraftLabs#961): the silicone and its
//! backing, the values that a data sheet does not give, and the way of pouring. They are read
//! into `mold::silicone_ask::SiliconeAsk`, which only the process `resin-silicone` uses; with
//! another process they stay as they are saved and change nothing.
//! Provenance: our own form; the `x-solidcraft-` keys are SolidCraft's documented dialog schema
//! (Apache-2.0), v0.60.2.

use crate::text::{t, tf};
use mold::silicone_ask::{Fill, SiliconeAsk, Typed};
use mold::silicone_check::{OVER_MM, PROCESS};
use serde_json::{Map, Value, json};

/// The heading of the materials and their values, and of the way of pouring.
const VALUES: &str = "section.silicone";
const POUR: &str = "section.silicone_pour";

/// The number fields as (key, text id of the title, heading). 0 is "not given", as for the
/// texture depth: SolidCraft's dialogs have no empty number field.
const NUMBERS: [(&str, &str, &str); 18] = [
    ("silicone_viscosity", "field.silicone_viscosity", VALUES),
    ("silicone_pot_life", "field.silicone_pot_life", VALUES),
    ("silicone_density", "field.silicone_density", VALUES),
    ("label_weight", "field.label_weight", VALUES),
    ("label_volume", "field.label_volume", VALUES),
    ("elongation", "field.elongation", VALUES),
    ("modulus", "field.modulus", VALUES),
    ("backing_elongation", "field.backing_elongation", VALUES),
    ("cast_viscosity", "field.cast_viscosity", VALUES),
    ("cast_pot_life", "field.cast_pot_life", VALUES),
    ("cast_density", "field.cast_density", VALUES),
    ("pressure", "field.pressure", POUR),
    ("vacuum", "field.vacuum", POUR),
    ("vacuum_time", "field.vacuum_time", POUR),
    ("room", "field.room", POUR),
    ("box_height", "field.box_height", POUR),
    ("box_length", "field.box_length", POUR),
    ("box_width", "field.box_width", POUR),
];
/// The ways up while the mold is filled, as (value, text id): turned over, the same way, an axis.
const FILL_WAYS: [(&str, &str); 8] = [
    ("turned", "choice.fill.turned"),
    ("same", "choice.fill.same"),
    ("+z", "choice.pull.z_plus"),
    ("-z", "choice.pull.z_minus"),
    ("+y", "choice.pull.y_plus"),
    ("-y", "choice.pull.y_minus"),
    ("+x", "choice.pull.x_plus"),
    ("-x", "choice.pull.x_minus"),
];
/// The yes-or-no fields as (key, text id of the title).
const SWITCHES: [(&str, &str); 5] = [
    ("vacuum_in_box", "field.vacuum_in_box"),
    ("vibration", "field.vibration"),
    ("off_board", "field.off_board"),
    ("all_directions", "field.all_directions"),
    ("silicone_filled", "field.silicone_filled"),
];
/// Every key of this file's fields, for the values that are kept (options.rs).
pub const FIELDS: [&str; 27] = [
    "silicone",
    "backing",
    "silicone_viscosity",
    "silicone_pot_life",
    "silicone_density",
    "label_weight",
    "label_volume",
    "elongation",
    "modulus",
    "backing_elongation",
    "cast_viscosity",
    "cast_pot_life",
    "cast_density",
    "silicone_over",
    "pressure",
    "vacuum",
    "vacuum_time",
    "vacuum_in_box",
    "vibration",
    "room",
    "box_height",
    "box_length",
    "box_width",
    "off_board",
    "fill_up",
    "all_directions",
    "silicone_filled",
];

/// The silicones of the list as `(id, name)`: those of the table that have values of their own
/// grade.
pub fn silicones() -> Result<Vec<(String, String)>, String> {
    let table = mold::data::materials()?;
    let named = |id: String| {
        let name = mold::data::name_of(&table, &id);
        (id, name)
    };
    Ok(mold::silicone_check::silicones()?
        .into_iter()
        .map(named)
        .collect())
}

/// Adds the fields to the dialog's `props`.
pub fn add(props: &mut Map<String, Value>) -> Result<(), String> {
    let choice = |id: &str, title: &str| json!({"const": id, "title": title});
    let list = |first: &'static str| -> Result<Vec<Value>, String> {
        let mut out = vec![choice("", t(first))];
        out.extend(silicones()?.iter().map(|(id, name)| choice(id, name)));
        Ok(out)
    };
    // SolidCraft draws a heading above every field that has one, so only the first field of a
    // section has it (CamCraftLabs#1505).
    let mut headed: Vec<&'static str> = Vec::new();
    let mut put = |key: &str, title: &'static str, section: &'static str, mut schema: Value| {
        schema["title"] = json!(t(title));
        if !headed.contains(&section) {
            schema["x-solidcraft-section"] = json!(t(section));
            headed.push(section);
        }
        props.insert(key.into(), schema);
    };
    for (key, title, first) in [
        ("silicone", "field.silicone", "choice.silicone.own"),
        ("backing", "field.backing", "choice.silicone.none"),
    ] {
        let schema = json!({"type": "string", "default": "", "oneOf": list(first)?});
        put(key, title, VALUES, schema);
    }
    for (key, title, section) in NUMBERS {
        let schema = json!({"type": "number", "default": 0, "minimum": 0});
        put(key, title, section, schema);
    }
    put(
        "silicone_over",
        "field.silicone_over",
        POUR,
        json!({"type": "number", "default": OVER_MM, "minimum": 0, "unit": "mm"}),
    );
    // Up while the mold is filled: a choice of its own, apart from the pull (the silicone's way up).
    let ways: Vec<Value> = FILL_WAYS
        .iter()
        .map(|(id, title)| choice(id, t(title)))
        .collect();
    put(
        "fill_up",
        "field.fill_up",
        POUR,
        json!({"type": "string", "default": "turned", "oneOf": ways}),
    );
    for (key, title) in SWITCHES {
        put(
            key,
            title,
            POUR,
            json!({"type": "boolean", "default": false}),
        );
    }
    Ok(())
}

/// The number of the field `key`; 0 and a field that is left out are "not given".
fn number(params: &Value, key: &str) -> Result<Option<f64>, String> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => {
            let x = v.as_f64().filter(|x| x.is_finite());
            let x = x.ok_or_else(|| tf("error.number", &[("field", &key)]))?;
            Ok((x != 0.0).then_some(x))
        }
    }
}

fn switch(params: &Value, key: &str) -> bool {
    params.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn id(params: &Value, key: &str) -> Option<String> {
    let text = params.get(key).and_then(Value::as_str).map(str::trim);
    text.filter(|x| !x.is_empty()).map(String::from)
}

/// The fields of `params` as the check takes them. For another process than the silicone mold
/// they are not read, so a value that was saved for a silicone mold never stops another check.
pub fn ask(params: &Value, process: &str) -> Result<SiliconeAsk, String> {
    if process != PROCESS {
        return Ok(SiliconeAsk::default());
    }
    let n = |key: &str| number(params, key);
    Ok(SiliconeAsk {
        built: Vec::new(),
        built_refused: None,
        silicone: id(params, "silicone"),
        backing: id(params, "backing"),
        typed: Typed {
            viscosity_cp: n("silicone_viscosity")?,
            pot_life_min: n("silicone_pot_life")?,
            density_g_cm3: n("silicone_density")?,
            net_weight_g: n("label_weight")?,
            net_volume_ml: n("label_volume")?,
        },
        cast: Typed {
            viscosity_cp: n("cast_viscosity")?,
            pot_life_min: n("cast_pot_life")?,
            density_g_cm3: n("cast_density")?,
            ..Typed::default()
        },
        elongation_pct: n("elongation")?,
        modulus_psi: n("modulus")?,
        backing_elongation_pct: n("backing_elongation")?,
        pressure_bar: n("pressure")?,
        vacuum_mbar: n("vacuum")?,
        vacuum_min: n("vacuum_time")?,
        vacuum_in_box: switch(params, "vacuum_in_box"),
        vibration: switch(params, "vibration"),
        room_c: n("room")?,
        over_mm: n("silicone_over")?,
        box_mm: n("box_height")?,
        board: !switch(params, "off_board"),
        fill: Fill::read(params.get("fill_up").and_then(Value::as_str).unwrap_or(""))?,
        all_directions: switch(params, "all_directions"),
        silicone_filled: switch(params, "silicone_filled"),
        box_length_mm: n("box_length")?,
        box_width_mm: n("box_width")?,
    })
}
