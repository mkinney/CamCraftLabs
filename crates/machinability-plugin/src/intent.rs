//! The design's machining intent (CamCraftLabs#395, the agent commands; the intent itself is
//! CamCraftLabs#396): material, machine, required finish, smallest tool and stock, kept in the
//! design (SolidCraft design storage, `storage@0.1`) beside the pass/fail requirement, so every
//! rating of the design uses the same values, whoever rates it. `set-intent` changes it, `intent`
//! reads it, and `rate` uses it over the plugin's settings and says where each value came from.
//! Plain Rust, tested natively; the host calls are in component/intent.rs.
//! Provenance: our own code; the idea of an intent kept with the part is from qsmits/go-no-go
//! (Apache-2.0, ideas only, no code copied); design storage is SolidCraft's `docs/plugins.md`,
//! "Design storage (`storage@0.1`)", v0.60.2.

mod change;
mod panel;

pub use change::{Change, apply_change, change};
pub use panel::{EDIT_ENTRY, SET_ENTRY, dialog, edit_values, line, sentence};

use crate::text::{field_error, t, tf};
use machinability::Settings;
use serde_json::{Map, Value, json};

/// The key of the intent in the plugin's design document.
pub const KEY: &str = "intent";
/// The fields of an intent, in the order the reply and the panel give them.
pub const FIELDS: [&str; 7] = [
    "material",
    "machine",
    "finish_ra",
    "tool_min_diameter",
    "stock",
    "hardened",
    "square_fit",
];
/// The machines an intent may name, as the tool directions of
/// `machinability::settings::parse_directions`, with the text id of what each one is.
pub const MACHINES: [(&str, &str); 5] = [
    ("3axis", "machine.top"),
    ("6", "machine.six"),
    ("3+2", "machine.six_tilted"),
    ("4axis", "machine.indexer_a"),
    ("4axis-b", "machine.indexer_b"),
];
/// The largest smallest-tool diameter, in mm: twice the rating dialog's largest radius (100 mm).
pub const MAX_TOOL_DIAMETER: f64 = 200.0;
/// The `remove` word that removes every field.
pub const REMOVE_ALL: &str = "all";

/// A machining intent: each field is optional, and a field it leaves out comes from the plugin's
/// settings (or their defaults).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Intent {
    /// A material id of the shared list (`machinability::material`).
    pub material: Option<String>,
    /// One of [`MACHINES`].
    pub machine: Option<String>,
    /// The required surface finish, Ra in micrometres (MACH-FINISH).
    pub finish_ra: Option<f64>,
    /// The diameter of the smallest end mill, mm.
    pub tool_min_diameter: Option<f64>,
    /// The stock block X, Y, Z, mm.
    pub stock: Option<[f64; 3]>,
    /// The part is hardened after machining (MACH-HARDEN, CamCraftLabs#617).
    pub hardened: Option<bool>,
    /// Something square goes into the part's pockets: a sharp inside corner is then relieved
    /// rather than rounded (CamCraftLabs#1285).
    pub square_fit: Option<bool>,
}

fn material(m: &str) -> Result<String, String> {
    // By its id, the name the rating dialog shows or a shop name of it (CamCraftLabs#1503).
    machinability::material::lookup(m.trim())
        .map(|(id, _)| id)
        .map_err(|e| field_error("material", &e))
}

fn machine(m: &str) -> Result<String, String> {
    let low = m.trim().to_ascii_lowercase();
    // The id (for an agent) or the name the Settings dialog shows (CamCraftLabs#1503).
    let found = MACHINES
        .iter()
        .find(|(id, _)| *id == low)
        .or_else(|| MACHINES.iter().find(|(_, title)| titled(title) == low));
    found.map(|(id, _)| id.to_string()).ok_or_else(|| {
        // The refusal names the machines as Settings shows them, not their ids (#1503).
        let names: Vec<String> = MACHINES
            .iter()
            .map(|(_, title)| t(title).to_string())
            .collect();
        field_error(
            "machine",
            &tf(
                "error.not_one_of",
                &[("value", &m), ("ids", &names.join("; "))],
            ),
        )
    })
}

/// The title of a machine text id, in lower case without its spaces at the ends.
fn titled(title: &'static str) -> String {
    t(title).trim().to_ascii_lowercase()
}

fn finish(x: f64) -> Result<f64, String> {
    machinability::finish::parse(&x.to_string()).map_err(|e| field_error("finish_ra", &e))
}

fn tool(d: f64) -> Result<f64, String> {
    if d.is_finite() && d > 0.0 && d <= MAX_TOOL_DIAMETER {
        Ok(d)
    } else {
        Err(field_error(
            "tool_min_diameter",
            &tf("error.above_zero", &[("max", &MAX_TOOL_DIAMETER)]),
        ))
    }
}

fn stock(v: [f64; 3]) -> Result<[f64; 3], String> {
    machinability::settings::size("stock", v)
}

/// `yes` or `no` (the dialog's words for the field `key`).
fn yes_no(key: &str, t: &str) -> Result<bool, String> {
    match t.trim().to_ascii_lowercase().as_str() {
        "yes" => Ok(true),
        "no" => Ok(false),
        _ => Err(field_error(key, &tf("error.yes_no", &[("value", &t)]))),
    }
}

fn number(v: &Value, key: &str) -> Result<f64, String> {
    v.as_f64()
        .filter(|x| x.is_finite())
        .ok_or_else(|| field_error(key, t("error.number")))
}

fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str, String> {
    v.as_str().ok_or_else(|| field_error(key, t("error.text")))
}

impl Intent {
    pub fn is_empty(&self) -> bool {
        *self == Intent::default()
    }

    /// Whether field `name` (one of [`FIELDS`]) is set.
    pub fn has(&self, name: &str) -> bool {
        match name {
            "material" => self.material.is_some(),
            "machine" => self.machine.is_some(),
            "finish_ra" => self.finish_ra.is_some(),
            "tool_min_diameter" => self.tool_min_diameter.is_some(),
            "stock" => self.stock.is_some(),
            "hardened" => self.hardened.is_some(),
            "square_fit" => self.square_fit.is_some(),
            _ => false,
        }
    }

    fn clear(&mut self, name: &str) {
        match name {
            "material" => self.material = None,
            "machine" => self.machine = None,
            "finish_ra" => self.finish_ra = None,
            "tool_min_diameter" => self.tool_min_diameter = None,
            "stock" => self.stock = None,
            "hardened" => self.hardened = None,
            "square_fit" => self.square_fit = None,
            _ => {}
        }
    }

    /// `self` with every field `other` sets taken from `other`.
    fn merge(&mut self, other: &Intent) {
        if let Some(v) = &other.material {
            self.material = Some(v.clone());
        }
        if let Some(v) = &other.machine {
            self.machine = Some(v.clone());
        }
        self.finish_ra = other.finish_ra.or(self.finish_ra);
        self.tool_min_diameter = other.tool_min_diameter.or(self.tool_min_diameter);
        self.stock = other.stock.or(self.stock);
        self.hardened = other.hardened.or(self.hardened);
        self.square_fit = other.square_fit.or(self.square_fit);
    }

    /// The intent as the design keeps it and the replies give it: only the fields it sets.
    pub fn to_json(&self) -> Value {
        let mut m = Map::new();
        if let Some(v) = &self.material {
            m.insert("material".into(), json!(v));
        }
        if let Some(v) = &self.machine {
            m.insert("machine".into(), json!(v));
        }
        if let Some(v) = self.finish_ra {
            m.insert("finish_ra".into(), json!(v));
        }
        if let Some(v) = self.tool_min_diameter {
            m.insert("tool_min_diameter".into(), json!(v));
        }
        if let Some(v) = self.stock {
            m.insert("stock".into(), json!(v));
        }
        if let Some(v) = self.hardened {
            m.insert("hardened".into(), json!(v));
        }
        if let Some(v) = self.square_fit {
            m.insert("square_fit".into(), json!(v));
        }
        Value::Object(m)
    }

    /// Reads an intent object, checking every field as `set-intent` does.
    pub fn from_json(v: &Value) -> Result<Intent, String> {
        let Value::Object(o) = v else {
            return Err(t("error.intent.object").into());
        };
        if let Some(k) = o.keys().find(|k| !FIELDS.contains(&k.as_str())) {
            return Err(tf(
                "error.intent.field",
                &[("field", k), ("fields", &FIELDS.join(", "))],
            ));
        }
        let stock_of = |v: &Value| -> Result<[f64; 3], String> {
            let a = v
                .as_array()
                .filter(|a| a.len() == 3)
                .ok_or_else(|| field_error("stock", t("error.size_list")))?;
            stock([
                number(&a[0], "stock")?,
                number(&a[1], "stock")?,
                number(&a[2], "stock")?,
            ])
        };
        let flag = |key: &str| {
            o.get(key)
                .map(|v| {
                    v.as_bool()
                        .ok_or_else(|| field_error(key, t("error.true_false")))
                })
                .transpose()
        };
        Ok(Intent {
            material: o
                .get("material")
                .map(|v| text(v, "material").and_then(material))
                .transpose()?,
            machine: o
                .get("machine")
                .map(|v| text(v, "machine").and_then(machine))
                .transpose()?,
            finish_ra: o
                .get("finish_ra")
                .map(|v| number(v, "finish_ra").and_then(finish))
                .transpose()?,
            tool_min_diameter: o
                .get("tool_min_diameter")
                .map(|v| number(v, "tool_min_diameter").and_then(tool))
                .transpose()?,
            stock: o.get("stock").map(stock_of).transpose()?,
            hardened: flag("hardened")?,
            square_fit: flag("square_fit")?,
        })
    }
}

/// The intent in the plugin's design document (`storage.get`'s `document`): `None` when it keeps
/// none (or an empty one), an error with what to do when the stored one does not read.
pub fn stored(document: &Value) -> Result<Option<Intent>, String> {
    match document.get(KEY) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => Intent::from_json(v)
            .map(|i| (!i.is_empty()).then_some(i))
            .map_err(|e| tf("error.intent.unreadable", &[("reason", &e)])),
    }
}

/// The reply of `set-intent`: the design's intent now and whether the call changed it.
pub fn set_reply(now: Option<&Intent>, changed: bool) -> Value {
    json!({KEY: now.map(Intent::to_json), "changed": changed})
}

/// The reply of `intent`: the design's intent (`null`: none), or the stored value and why it
/// does not read.
pub fn read_reply(document: &Value) -> Value {
    match stored(document) {
        Ok(i) => json!({KEY: i.as_ref().map(Intent::to_json)}),
        Err(why) => json!({KEY: document.get(KEY), "error": why}),
    }
}

/// The settings of a rating: the plugin's settings (`values`, the dialog's fields), with every
/// field the design's intent sets on top; and the reply's `intent`, which gives the design's
/// intent, the values used and where each came from (`design`, `settings` or `panel`).
pub fn settings(values: &Value, intent: Option<&Intent>) -> Result<(Settings, Value), String> {
    let mut s = crate::options::settings(values)?;
    let i = intent.cloned().unwrap_or_default();
    let mut machine = values
        .get("directions")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .unwrap_or("3axis")
        .to_string();
    if let Some(m) = &i.material {
        s.material = m.clone();
    }
    if let Some(m) = &i.machine {
        s.directions = machinability::settings::parse_directions(m)?;
        machine = m.clone();
    }
    // The side that the panel shows, or that a click asks for, goes over both (CamCraftLabs#1642).
    let side = crate::other_sides::over(values, &mut s)?;
    if let Some(f) = i.finish_ra {
        s.finish_ra = f;
    }
    if let Some(d) = i.tool_min_diameter {
        s.tool_min_radius = d / 2.0;
    }
    if let Some(v) = i.stock {
        s.stock = Some(v);
    }
    if let Some(h) = i.hardened {
        s.hardened = h;
    }
    if let Some(q) = i.square_fit {
        s.square_fit = Some(q);
    }
    let mut from = Map::new();
    for f in FIELDS {
        let source = if i.has(f) { "design" } else { "settings" };
        from.insert(f.into(), json!(source));
    }
    if let Some(side) = side {
        machine = side;
        from.insert("machine".into(), json!("panel"));
    }
    let used = json!({
        "design": intent.map(Intent::to_json),
        "material": s.material,
        "machine": machine,
        "finish_ra": s.finish_ra,
        "tool_min_diameter": s.tool_min_radius * 2.0,
        "stock": s.stock,
        "hardened": s.hardened,
        "square_fit": s.square_fit.unwrap_or(false),
        "from": from,
    });
    Ok((s, used))
}

/// The `set-intent` entry's input schema: every field optional; empty text or 0 keeps the
/// design's value, `remove` takes fields out. Closed (`additionalProperties: false`), so an
/// agent's misspelt field is refused before the plugin runs (SolidCraft `docs/plugins.md`,
/// "Plugins as tools for agents", "Strict arguments").
pub fn schema() -> Value {
    // The names the Settings dialog shows, not the ids; the field takes the ids for an agent.
    let machines: Vec<String> = MACHINES
        .iter()
        .map(|(_, title)| t(title).to_string())
        .collect();
    let length = |title: &str| json!({"type": "number", "title": title, "default": 0, "minimum": 0, "unit": "mm"});
    let stock = |axis: &str| length(&tf("field.intent.stock", &[("axis", &axis)]));
    json!({"type": "object", "additionalProperties": false, "properties": {
        "material": {"type": "string", "title": t("field.material"), "default": "",
            "description": t("field.intent.material.help")},
        "machine": {"type": "string", "title": t("field.machine"), "default": "",
            "description": tf("field.intent.machine.help", &[("machines", &machines.join("; "))])},
        "finish_ra": {"type": "number", "title": t("field.intent.finish"),
            "description": t("field.intent.finish.help"),
            "default": 0, "minimum": 0},
        "tool_min_diameter": length(t("field.intent.tool")),
        "stock_x": stock("X"),
        "stock_y": stock("Y"),
        "stock_z": stock("Z"),
        "hardened": {"type": "string", "title": t("field.intent.hardened"), "default": "",
            "enum": ["", "yes", "no"],
            "description": t("field.intent.hardened.help")},
        "square_fit": {"type": "string", "title": t("field.intent.square_fit"), "default": "",
            "enum": ["", "yes", "no"],
            "description": t("field.intent.square_fit.help")},
        "remove": {"type": "string", "title": t("field.intent.remove"), "default": "",
            "description": tf("field.intent.remove.help", &[("all", &REMOVE_ALL)])}
    }})
}

/// Puts the intent a rating used in it: the reply's `intent` (`used`, from [`settings`]) and the
/// panel's sentence (CamCraftLabs#396: the design's intent, or that the plugin settings were
/// used) in the rows under the score, as many as it needs, so that no field of the intent is cut
/// off. Called after `requirement::add`, so it comes above the requirement's verdict.
pub fn add(rated: &mut crate::Rated, used: Value, intent: Option<&Intent>) {
    rated.reply[KEY] = used;
    let rating = &mut rated.model.rating;
    let at = rating.len().min(1);
    rating.insert(at, sentence(intent));
    let saved = crate::list::Saved::new(rated.model.clone(), t("status.rated"));
    rated.cells = crate::report::screen(&saved);
}
