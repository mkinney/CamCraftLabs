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
pub use panel::{CHANGED, EDIT_ENTRY, NONE, SET_ENTRY, dialog, edit_values, sentence};

use machinability::Settings;
use serde_json::{Map, Value, json};

/// The key of the intent in the plugin's design document.
pub const KEY: &str = "intent";
/// The fields of an intent, in the order the reply and the panel give them.
pub const FIELDS: [&str; 6] = [
    "material",
    "machine",
    "finish_ra",
    "tool_min_diameter",
    "stock",
    "hardened",
];
/// The machines an intent may name, as the tool directions of
/// `machinability::settings::parse_directions`, with what each one is.
pub const MACHINES: [(&str, &str); 5] = [
    ("3axis", "3-axis mill, from the top only"),
    ("6", "3-axis mill, the part turned to any of its six sides"),
    ("3+2", "3+2: the six sides and the 45 degree directions"),
    ("4axis", "4-axis indexer around X (A axis)"),
    ("4axis-b", "4-axis indexer around Y (B axis)"),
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
}

fn material(m: &str) -> Result<String, String> {
    machinability::material::lookup(m.trim())
        .map(|(id, _)| id)
        .map_err(|e| format!("material: {e}"))
}

fn machine(m: &str) -> Result<String, String> {
    let t = m.trim().to_ascii_lowercase();
    MACHINES
        .iter()
        .find(|(id, _)| *id == t)
        .map(|(id, _)| id.to_string())
        .ok_or_else(|| {
            let ids: Vec<&str> = MACHINES.iter().map(|(id, _)| *id).collect();
            format!("machine: `{m}` is not one of {}", ids.join(", "))
        })
}

fn finish(x: f64) -> Result<f64, String> {
    machinability::finish::parse(&x.to_string()).map_err(|e| format!("finish_ra: {e}"))
}

fn tool(d: f64) -> Result<f64, String> {
    if d.is_finite() && d > 0.0 && d <= MAX_TOOL_DIAMETER {
        Ok(d)
    } else {
        Err(format!(
            "tool_min_diameter: give a number above 0 and at most {MAX_TOOL_DIAMETER} mm"
        ))
    }
}

fn stock(v: [f64; 3]) -> Result<[f64; 3], String> {
    machinability::settings::size("stock", v)
}

/// `yes` or `no` (the dialog's words for the hardened field).
fn yes_no(t: &str) -> Result<bool, String> {
    match t.trim().to_ascii_lowercase().as_str() {
        "yes" => Ok(true),
        "no" => Ok(false),
        _ => Err(format!("hardened: give yes or no, not `{t}`")),
    }
}

fn number(v: &Value, key: &str) -> Result<f64, String> {
    v.as_f64()
        .filter(|x| x.is_finite())
        .ok_or(format!("{key}: give a number"))
}

fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str, String> {
    v.as_str().ok_or(format!("{key}: give text"))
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
        Value::Object(m)
    }

    /// Reads an intent object, checking every field as `set-intent` does.
    pub fn from_json(v: &Value) -> Result<Intent, String> {
        let Value::Object(o) = v else {
            return Err("the intent is not an object".into());
        };
        if let Some(k) = o.keys().find(|k| !FIELDS.contains(&k.as_str())) {
            return Err(format!(
                "`{k}` is not an intent field; the fields are {}",
                FIELDS.join(", ")
            ));
        }
        let stock_of = |v: &Value| -> Result<[f64; 3], String> {
            let a = v
                .as_array()
                .filter(|a| a.len() == 3)
                .ok_or("stock: give [x, y, z] in mm")?;
            stock([
                number(&a[0], "stock")?,
                number(&a[1], "stock")?,
                number(&a[2], "stock")?,
            ])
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
            hardened: o
                .get("hardened")
                .map(|v| v.as_bool().ok_or("hardened: give true or false"))
                .transpose()?,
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
            .map_err(|e| {
                format!("the design's intent does not read ({e}); set it again with set-intent, or remove it with remove \"all\"")
            }),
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
/// intent, the values used and where each came from (`design` or `settings`).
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
    let mut from = Map::new();
    for f in FIELDS {
        let source = if i.has(f) { "design" } else { "settings" };
        from.insert(f.into(), json!(source));
    }
    let used = json!({
        "design": intent.map(Intent::to_json),
        "material": s.material,
        "machine": machine,
        "finish_ra": s.finish_ra,
        "tool_min_diameter": s.tool_min_radius * 2.0,
        "stock": s.stock,
        "hardened": s.hardened,
        "from": from,
    });
    Ok((s, used))
}

/// The `set-intent` entry's input schema: every field optional; empty text or 0 keeps the
/// design's value, `remove` takes fields out. Closed (`additionalProperties: false`), so an
/// agent's misspelt field is refused before the plugin runs (SolidCraft `docs/plugins.md`,
/// "Plugins as tools for agents", "Strict arguments").
pub fn schema() -> Value {
    let machines: Vec<String> = MACHINES
        .iter()
        .map(|(id, t)| format!("{id} ({t})"))
        .collect();
    let length = |title: &str| json!({"type": "number", "title": title, "default": 0, "minimum": 0, "unit": "mm"});
    json!({"type": "object", "additionalProperties": false, "properties": {
        "material": {"type": "string", "title": "Material", "default": "",
            "description": "A material id of the rating dialog's list, for example aluminum-6061 or stainless-304. Empty: keep."},
        "machine": {"type": "string", "title": "Machine", "default": "",
            "description": format!("One of: {}. Empty: keep.", machines.join("; "))},
        "finish_ra": {"type": "number", "title": "Required finish, Ra in micrometres (0 = keep)",
            "default": 0, "minimum": 0},
        "tool_min_diameter": length("Smallest tool diameter (0 = keep)"),
        "stock_x": length("Stock X (0 = keep)"),
        "stock_y": length("Stock Y (0 = keep)"),
        "stock_z": length("Stock Z (0 = keep)"),
        "hardened": {"type": "string", "title": "Hardened after machining (steels)", "default": "",
            "enum": ["", "yes", "no"],
            "description": "yes: a steel part quenched after machining (MACH-HARDEN); no: not hardened. Empty: keep."},
        "remove": {"type": "string", "title": "Remove fields", "default": "",
            "description": format!("Fields to take out, for example \"finish_ra stock\", or {REMOVE_ALL}. Empty: none.")}
    }})
}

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
            .map_or(m.as_str(), |(_, t)| t);
        parts.push(title.to_string());
    }
    if let Some(f) = i.finish_ra {
        parts.push(format!("finish Ra {f} µm"));
    }
    if let Some(d) = i.tool_min_diameter {
        parts.push(format!("smallest tool {d} mm"));
    }
    if let Some([x, y, z]) = i.stock {
        parts.push(format!("stock {x} x {y} x {z} mm"));
    }
    if let Some(h) = i.hardened {
        parts.push(
            if h {
                "hardened after machining"
            } else {
                "not hardened"
            }
            .to_string(),
        );
    }
    format!("Rated with the design's intent: {}.", parts.join(", "))
}

/// Puts the intent a rating used in it: the reply's `intent` (`used`, from [`settings`]) and the
/// panel's sentence (CamCraftLabs#396: the design's intent, or that the plugin settings were
/// used) in the rows under the score, as many as it needs, so that no field of the intent is cut
/// off. Called after `requirement::add`, so it comes above the requirement's verdict.
pub fn add(rated: &mut crate::Rated, used: Value, intent: Option<&Intent>) {
    rated.reply[KEY] = used;
    let rating = &mut rated.model.rating;
    let at = rating.len().min(1);
    let rows = crate::panel::wrap(&sentence(intent), crate::panel::WIDTH);
    rating.splice(at..at, rows);
    let saved = crate::list::Saved {
        model: rated.model.clone(),
        view: Default::default(),
        chosen: None,
        status: crate::rated::RATED.into(),
    };
    rated.cells = crate::report::screen(&saved);
}
