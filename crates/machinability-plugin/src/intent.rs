//! The machining intent of a design (CamCraftLabs#396): the material, the machine (3-axis, 3+2 or
//! 4-axis), the required finish (Ra), the smallest tool's diameter and, optionally, the stock. It
//! is kept in the design itself (SolidCraft design storage, `storage@0.1`, in the same document
//! as the pass/fail requirement of #398), so two people who rate the same design rate it the same
//! way. A rating uses the design's intent when it has one, else the plugin settings, and the
//! panel and the reply say which. The dialog is intent/schema.rs.
//! Provenance: our own code; the idea of keeping the intent in the design is from
//! qsmits/go-no-go (Apache-2.0, ideas only, no code copied); the materials, finishes and tool
//! directions are the machinability crate's.

mod schema;

pub use schema::{dialog, schema};

use crate::Rated;
use machinability::Settings;
use serde_json::{Map, Value, json};

/// The key of the intent in the plugin's design document.
pub const KEY: &str = "intent";
/// The entry that keeps a new intent in the design and rates the design with it.
pub const ENTRY: &str = "intent";
/// The entry that opens [`ENTRY`]'s dialog filled with the design's intent (the panel's
/// **Edit intent** button).
pub const EDIT_ENTRY: &str = "intent-edit";
/// The call field that removes the design's intent.
pub const UNSET: &str = "unset";
/// The machines of an intent: the tool directions of the CLI's `--directions`, and their words.
pub const MACHINES: [(&str, &str); 7] = [
    ("3axis", "3-axis"),
    ("6", "3-axis, part flipped to six sides"),
    ("3+2", "3+2"),
    ("4axis-a", "4-axis, rotary A"),
    ("4axis-a-reclamp", "4-axis, rotary A, re-clamped"),
    ("4axis-b", "4-axis, rotary B"),
    ("4axis-b-reclamp", "4-axis, rotary B, re-clamped"),
];
/// The machine of an intent that names none: the shared default, the top only (CamCraftLabs#261).
pub const DEFAULT_MACHINE: &str = "3axis";
/// The largest smallest-tool diameter in mm: twice the rate dialog's largest radius (100 mm).
pub const MAX_TOOL_DIAMETER: f64 = 200.0;

/// The machining intent of a design, every field checked.
#[derive(Debug, Clone, PartialEq)]
pub struct Intent {
    /// An id of data/machinability/materials.json.
    pub material: String,
    /// One of [`MACHINES`].
    pub machine: String,
    /// The required finish, Ra in µm: one of the choices of data/machinability/finish.json.
    pub finish_ra: f64,
    /// The smallest tool's diameter in mm; the rating's smallest tool radius is half of it.
    pub tool_diameter: f64,
    /// The stock size X, Y, Z in mm; `None` when the intent gives none.
    pub stock: Option<[f64; 3]>,
}

/// The words of machine `id` for the panel.
pub fn machine_words(id: &str) -> &'static str {
    MACHINES
        .iter()
        .find(|(m, _)| *m == id)
        .map_or("3-axis", |(_, w)| w)
}

/// A finish given as `standard`, an Ra in µm (`1.6`, as text or a number) or in µin (`63uin`),
/// which must be one of the Ra choices: what the page and the dialog offer.
fn finish(v: Option<&Value>) -> Result<f64, String> {
    let text = match v {
        None | Some(Value::Null) => return Ok(machinability::finish::STANDARD_UM),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(_) => return Err("finish: give an Ra such as 1.6, or \"standard\"".into()),
    };
    let ra = machinability::finish::parse(&text)?;
    let grades = machinability::finish::grades()?;
    let choices: Vec<String> = grades.iter().map(|g| g.ra_um.to_string()).collect();
    machinability::finish::grade_of(&grades, ra)
        .map(|g| g.ra_um)
        .ok_or(format!(
            "finish: Ra {ra} µm is not one of the choices ({} µm)",
            choices.join(", ")
        ))
}

fn number(v: &Value, key: &str) -> Result<Option<f64>, String> {
    match v.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(x) => x
            .as_f64()
            .filter(|x| x.is_finite())
            .map(Some)
            .ok_or(format!("{key}: give a number")),
    }
}

/// The stock of an intent: `[x, y, z]` (as the design keeps it), or the dialog's `stock` choice
/// `given` with `stock_x`, `stock_y` and `stock_z`; absent, `null`, `none` or all three 0: none.
fn stock(v: &Value) -> Result<Option<[f64; 3]>, String> {
    let given = |x: [f64; 3]| machinability::settings::size("stock", x).map(Some);
    match v.get("stock") {
        Some(Value::Array(a)) => {
            let n: Vec<f64> = a.iter().filter_map(Value::as_f64).collect();
            match n.as_slice() {
                [x, y, z] => given([*x, *y, *z]),
                _ => Err("stock: give three numbers X, Y, Z in mm".into()),
            }
        }
        Some(Value::String(s)) if s.trim() == crate::options::NO_LIMIT => Ok(None),
        None | Some(Value::Null) | Some(Value::String(_)) => {
            let mut x = [0.0; 3];
            for (k, axis) in ["stock_x", "stock_y", "stock_z"].iter().enumerate() {
                x[k] = number(v, axis)?.unwrap_or(0.0);
            }
            if x.iter().all(|a| *a == 0.0) {
                Ok(None)
            } else {
                given(x)
            }
        }
        Some(_) => Err("stock: give three numbers X, Y, Z in mm".into()),
    }
}

/// Reads an intent: the object the design keeps, or the fields of an `intent` call. A field left
/// out takes the shared default (aluminum 6061, the top only, the standard finish, a 6 mm tool,
/// no stock). Errors name the field.
pub fn read(v: &Value) -> Result<Intent, String> {
    if !v.is_object() {
        return Err("the intent is not an object".into());
    }
    let material = match v.get("material").and_then(Value::as_str).map(str::trim) {
        None | Some("") => machinability::material::DEFAULT.to_string(),
        Some(m) => machinability::material::lookup(m)?.0,
    };
    let machine = match v.get("machine").and_then(Value::as_str).map(str::trim) {
        None | Some("") => DEFAULT_MACHINE.to_string(),
        Some(m) if MACHINES.iter().any(|(id, _)| *id == m) => m.to_string(),
        Some(m) => {
            let ids: Vec<&str> = MACHINES.iter().map(|(id, _)| *id).collect();
            return Err(format!("machine `{m}`: give one of {}", ids.join(", ")));
        }
    };
    let tool_diameter = number(v, "tool_diameter")?
        .unwrap_or(2.0 * machinability::settings::DEFAULT_TOOL_MIN_RADIUS);
    if !(tool_diameter > 0.0 && tool_diameter <= MAX_TOOL_DIAMETER) {
        return Err(format!(
            "tool_diameter: give a number above 0 and at most {MAX_TOOL_DIAMETER} mm"
        ));
    }
    Ok(Intent {
        material,
        machine,
        finish_ra: finish(v.get("finish").or_else(|| v.get("finish_ra")))?,
        tool_diameter,
        stock: stock(v)?,
    })
}

/// The intent as the design keeps it.
pub fn to_json(i: &Intent) -> Value {
    let mut o = Map::new();
    o.insert("material".into(), json!(i.material));
    o.insert("machine".into(), json!(i.machine));
    o.insert("finish_ra".into(), json!(i.finish_ra));
    o.insert("tool_diameter".into(), json!(i.tool_diameter));
    if let Some(s) = i.stock {
        o.insert("stock".into(), json!(s));
    }
    Value::Object(o)
}

/// What an `intent` call asks for: the intent to keep, or `None` to remove the design's intent
/// ([`UNSET`]). Checked before anything is stored or rated.
pub fn change(params: &Value) -> Result<Option<Intent>, String> {
    if params.get(UNSET).and_then(Value::as_bool) == Some(true) {
        return Ok(None);
    }
    read(params).map(Some)
}

/// The document to store for `want` (`None`: no intent), or `None` when `document` already holds
/// it, so that nothing is written and no undo step is made. Other keys (the requirement) stay.
pub fn apply_change(document: &Value, want: Option<&Intent>) -> Option<Value> {
    let now = document.get(KEY);
    let want_json = want.map(to_json);
    if now == want_json.as_ref() {
        return None;
    }
    let mut doc = match document {
        Value::Object(m) => m.clone(),
        _ => Map::new(),
    };
    match want_json {
        Some(v) => doc.insert(KEY.into(), v),
        None => doc.remove(KEY),
    };
    Some(Value::Object(doc))
}

/// Where a rating's intent comes from.
#[derive(Debug, Clone, PartialEq)]
pub enum Source {
    /// The design keeps this intent.
    Design(Intent),
    /// The design keeps none: the plugin settings apply.
    Settings,
    /// The design keeps one that does not read (why): the plugin settings apply.
    Unreadable(String),
}

/// The intent in the plugin's design document (`storage.get`'s `document`).
pub fn source(document: &Value) -> Source {
    match document.get(KEY) {
        None | Some(Value::Null) => Source::Settings,
        Some(v) => match read(v) {
            Ok(i) => Source::Design(i),
            Err(why) => Source::Unreadable(why),
        },
    }
}

/// The settings of a rating: `s` (the plugin settings) with the design's intent over them. The
/// intent's five fields win; the rest (coolant, machine travel ...) stay the plugin's.
pub fn apply(source: &Source, mut s: Settings) -> Settings {
    if let Source::Design(i) = source {
        s.material = i.material.clone();
        if let Ok(d) = machinability::settings::parse_directions(&i.machine) {
            s.directions = d;
        }
        s.finish_ra = i.finish_ra;
        s.tool_min_radius = i.tool_diameter / 2.0;
        s.stock = i.stock;
    }
    s
}

/// The panel's sentence: the design's intent, or that the plugin settings were used.
pub fn sentence(source: &Source) -> String {
    let i = match source {
        Source::Design(i) => i,
        Source::Settings => {
            return "No intent in the design: rated with the plugin settings (Edit intent).".into();
        }
        Source::Unreadable(why) => {
            return format!(
                "The design's intent does not read ({why}): rated with the plugin settings."
            );
        }
    };
    let material =
        machinability::material::lookup(&i.material).map_or(i.material.clone(), |(_, m)| m.name);
    let finish = machinability::finish::grades()
        .map(|g| machinability::finish::label(&g, i.finish_ra))
        .unwrap_or(format!("Ra {} µm", i.finish_ra));
    let mm = crate::panel::mm;
    let stock = match i.stock {
        Some([x, y, z]) => format!("stock {} x {} x {} mm", mm(x), mm(y), mm(z)),
        None => "no stock size".into(),
    };
    format!(
        "Intent of the design: {material}, {}, {finish}, {} mm tool, {stock}.",
        machine_words(&i.machine),
        mm(i.tool_diameter)
    )
}

/// The reply's `intent`: where the settings came from and, from the design, its intent.
pub fn reply(source: &Source) -> Value {
    match source {
        Source::Design(i) => {
            let mut v = to_json(i);
            v["source"] = json!("design");
            if i.stock.is_none() {
                v["stock"] = Value::Null;
            }
            v
        }
        Source::Settings => json!({"source": "settings"}),
        Source::Unreadable(why) => json!({"source": "settings", "error": why}),
    }
}

/// The most panel rows of the intent's sentence.
pub const ROWS: usize = 3;

/// Puts where the intent came from in a rating: the reply's `intent`, and its sentence in the
/// panel's first rows under the status (above the requirement's verdict, when there is one).
pub fn add(rated: &mut Rated, source: &Source) {
    rated.reply[KEY] = reply(source);
    let rating = &mut rated.model.rating;
    let at = rating.len().min(1);
    rating.splice(at..at, crate::panel::rows_of(&sentence(source), ROWS));
    let saved = crate::list::Saved {
        model: rated.model.clone(),
        view: Default::default(),
        chosen: None,
        status: crate::rated::RATED.into(),
    };
    rated.cells = crate::report::screen(&saved);
}
