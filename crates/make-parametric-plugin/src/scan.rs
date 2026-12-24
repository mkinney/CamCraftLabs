//! The scan: every plain-number input of the design's features and sketch dimensions, read from
//! SolidCraft's replies. `parameters.list` gives every model parameter (each feature input and
//! each driving sketch dimension is one, `d1`, `d2`, …) with its expression, unit and value;
//! `document.inspect` gives each feature's type; `sketch.inspect` gives each sketch dimension's
//! kind; `timeline.inspect` gives an extrude's operation (a cut is a pocket).
//! Provenance: our own code against the replies of SolidCraft 0.67.0's `parameters.list`,
//! `document.inspect`, `sketch.inspect` and `timeline.inspect` (their schemas in
//! crates/engine/src/schema, Apache-2.0).

use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

/// What a number measures, from its parameter's unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Quantity {
    Length,
    Angle,
    Unitless,
}

impl Quantity {
    /// The quantity of a parameter's unit; `None` for a text parameter.
    pub fn of_unit(unit: &str) -> Option<Quantity> {
        match unit.trim() {
            "text" => None,
            "" => Some(Quantity::Unitless),
            "deg" | "rad" | "°" => Some(Quantity::Angle),
            _ => Some(Quantity::Length),
        }
    }

    /// Its name in a reply: `length`, `angle` or `count`.
    pub fn as_str(self) -> &'static str {
        match self {
            Quantity::Length => "length",
            Quantity::Angle => "angle",
            Quantity::Unitless => "count",
        }
    }

    /// The quantity [`Quantity::as_str`] names.
    pub fn from_name(name: &str) -> Option<Quantity> {
        match name {
            "length" => Some(Quantity::Length),
            "angle" => Some(Quantity::Angle),
            "count" => Some(Quantity::Unitless),
            _ => None,
        }
    }
}

/// Where a number is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// A feature's input (a hole's diameter, an extrude's distance).
    Feature,
    /// A driving dimension of a sketch.
    Sketch,
}

/// One plain-number input.
#[derive(Debug, Clone, PartialEq)]
pub struct Input {
    /// Its model parameter, which `parameters.change` sets (`d7`).
    pub param: String,
    pub source: Source,
    /// The feature or sketch it belongs to, by name.
    pub owner: String,
    /// That feature's type (`Hole`, `Fillet`, `Sketch`).
    pub owner_type: String,
    /// The input's label (`Diameter`), or a sketch dimension's kind (`DiameterDimension`).
    pub field: String,
    /// A sketch dimension's own type key when SolidCraft gives one (`distance_x`); else empty.
    pub sub: String,
    /// An extrude's operation (`cut`, `join`, `new_body`), or [`UNREAD`]; else empty.
    pub operation: String,
    pub quantity: Quantity,
    /// Its unit as SolidCraft lists it (`mm`, `deg`, empty for none).
    pub unit: String,
    /// Its value in mm or degrees.
    pub value: f64,
    /// Its value in its own unit.
    pub display_value: f64,
    /// Its expression now: a plain number.
    pub expression: String,
}

/// A feature of the timeline.
#[derive(Debug, Clone, PartialEq)]
pub struct Feature {
    pub id: u64,
    pub name: String,
    pub kind: String,
    /// It fails to build. SolidCraft refuses a plugin run that changes such a feature and leaves
    /// it failing, so its inputs are not offered.
    pub failing: bool,
}

/// True for a plain number, with or without a unit: `6.6`, `-2`, `6.6 mm`, `0.25in`, `90 deg`.
/// An expression that names anything else (`wall*2`, `d3`, `10 + 2`) is not.
pub fn is_plain(expression: &str) -> bool {
    const UNITS: [&str; 9] = ["inch", "deg", "rad", "mm", "cm", "in", "ft", "m", "°"];
    let s = expression.trim();
    let num = UNITS
        .iter()
        .find_map(|u| s.strip_suffix(u))
        .unwrap_or(s)
        .trim();
    // Only digits, a point, a sign and an exponent: `f64::from_str` also reads `inf` and `NaN`.
    let digits = num
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E'));
    digits
        && num.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | '+'))
        && num.parse::<f64>().is_ok_and(f64::is_finite)
}

/// The features of a `document.inspect` reply's timeline (in full or in summary).
pub fn features(doc: &Value) -> Vec<Feature> {
    doc.get("timeline")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|r| {
                    Some(Feature {
                        id: r.get("id")?.as_u64()?,
                        name: r.get("name")?.as_str()?.to_string(),
                        kind: bare_kind(r.get("type")?.as_str()?).to_string(),
                        failing: r.get("error").is_some_and(|e| !e.is_null()),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// A timeline type without the `Feature` that SolidCraft ends it with: `BoxFeature` is `Box`,
/// `Sketch` stays. The names compare it with the word, and with SolidCraft's `Box1`.
fn bare_kind(kind: &str) -> &str {
    kind.strip_suffix("Feature").unwrap_or(kind)
}

/// True for a feature type that is a sketch.
pub fn is_sketch(kind: &str) -> bool {
    kind.to_ascii_lowercase().contains("sketch")
}

/// True for a feature type whose operation names what a distance does (an extrude).
pub fn is_extrude(kind: &str) -> bool {
    kind.to_ascii_lowercase().contains("extrude")
}

/// A sketch dimension: its sketch, kind and type key.
#[derive(Debug, Clone, PartialEq)]
pub struct Dim {
    pub sketch: String,
    pub kind: String,
    pub sub: String,
}

/// The operation of an extrude that the scan of a large design did not read.
pub const UNREAD: &str = "unread";

/// The names of the features that fail.
pub fn failing(features: &[Feature]) -> HashSet<&str> {
    features
        .iter()
        .filter(|f| f.failing)
        .map(|f| f.name.as_str())
        .collect()
}

/// The kind of a 3D sketch dimension as its planar twin is called: SolidCraft lists a 3D one by
/// its type only.
fn wire_kind(sub: &str) -> &'static str {
    match sub {
        "radius" => "RadialDimension",
        "angle" => "AngularDimension",
        _ => "LinearDimension",
    }
}

/// The driving dimensions of `sketch.inspect` replies, by parameter: the planar ones
/// (`constraints`) and those of 3D curves (`wire_constraints`).
pub fn sketch_dims(replies: &[Value]) -> HashMap<String, Dim> {
    let mut dims = HashMap::new();
    for r in replies {
        let sketch = r.get("name").and_then(Value::as_str).unwrap_or_default();
        for list in ["constraints", "wire_constraints"] {
            let rows = r.get(list).and_then(Value::as_array);
            for c in rows.into_iter().flatten() {
                let text = |k: &str| c.get(k).and_then(Value::as_str);
                let Some(param) = text("param") else {
                    continue;
                };
                let sub = text("type").unwrap_or_default();
                let kind = text("name").unwrap_or_else(|| wire_kind(sub));
                dims.entry(param.to_string()).or_insert(Dim {
                    sketch: sketch.to_string(),
                    kind: kind.to_string(),
                    sub: sub.to_string(),
                });
            }
        }
    }
    dims
}

/// The operation of each `timeline.inspect` reply's feature, by feature name; empty when the
/// feature has none.
pub fn operations(replies: &[Value]) -> HashMap<String, String> {
    replies
        .iter()
        .filter_map(|r| {
            let name = r.get("name")?.as_str()?;
            let op = r
                .get("definition")?
                .get("operation")
                .and_then(Value::as_str)
                .unwrap_or_default();
            Some((name.to_string(), op.to_ascii_lowercase()))
        })
        .collect()
}

/// The sources that `parameters.list` filters by; together they are every parameter.
pub const SOURCES: [&str; 4] = ["user", "sketch", "driven", "feature"];

/// `parameters.list` replies as one.
pub fn joined(replies: &[Value]) -> Value {
    let all: Vec<&Value> = replies.iter().flat_map(rows).collect();
    json!({ "parameters": all })
}

/// Every parameter name of a `parameters.list` reply: names a new parameter may not take.
pub fn taken_names(list: &Value) -> Vec<String> {
    rows(list)
        .filter_map(|r| r.get("name").and_then(Value::as_str).map(String::from))
        .collect()
}

pub(crate) fn rows(list: &Value) -> impl Iterator<Item = &Value> {
    list.get("parameters")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

/// The plain-number inputs of a `parameters.list` reply (all parameters), with the features of
/// the timeline, the sketch dimensions and the extrudes' operations. Inputs that are already an
/// expression, read-only (driven) dimensions, text parameters, user parameters, zeros,
/// parameters that do not evaluate, the inputs of a failing feature and the dimensions of a
/// sketch that was not read are left out (skip.rs says why).
pub fn inputs(
    list: &Value,
    features: &[Feature],
    dims: &HashMap<String, Dim>,
    ops: &HashMap<String, String>,
) -> Vec<Input> {
    let kind_of: HashMap<&str, &str> = features
        .iter()
        .map(|f| (f.name.as_str(), f.kind.as_str()))
        .collect();
    let failing = failing(features);
    let mut out = Vec::new();
    for r in rows(list) {
        let text = |k: &str| r.get(k).and_then(Value::as_str).unwrap_or_default();
        let (name, expression, unit) = (text("name"), text("expression"), text("unit"));
        let read_only = r.get("read_only").and_then(Value::as_bool) == Some(true);
        let has_error = r.get("error").is_some_and(|e| !e.is_null());
        let has_text = r.get("text").is_some_and(|e| !e.is_null());
        let (Some(value), Some(quantity)) = (
            r.get("value").and_then(Value::as_f64),
            Quantity::of_unit(unit),
        ) else {
            continue;
        };
        // A zero (an unused taper, an offset of nothing) is not a size worth a name.
        let zero = value == 0.0;
        if read_only || has_error || has_text || zero || !is_plain(expression) || name.is_empty() {
            continue;
        }
        let display_value = r
            .get("display_value")
            .and_then(Value::as_f64)
            .unwrap_or(value);
        let (source, owner, owner_type, field, sub) = match text("source") {
            "feature" => {
                let owner = text("feature");
                // The machinability plugin's drawn vise jaws are no part of the design
                // (CamCraftLabs#1085): Make Parametric never offers their numbers.
                if owner.starts_with(machinability::jaws::prefix()) {
                    continue;
                }
                let kind = kind_of.get(owner).copied().unwrap_or_default();
                (Source::Feature, owner, kind, text("input"), "")
            }
            "sketch" => match dims.get(name) {
                Some(d) => (
                    Source::Sketch,
                    d.sketch.as_str(),
                    "Sketch",
                    d.kind.as_str(),
                    d.sub.as_str(),
                ),
                None => continue,
            },
            _ => continue,
        };
        if failing.contains(owner) {
            continue;
        }
        let operation = match ops.get(owner) {
            Some(op) => op.clone(),
            None if is_extrude(owner_type) => UNREAD.to_string(),
            None => String::new(),
        };
        out.push(Input {
            param: name.to_string(),
            source,
            owner: owner.to_string(),
            owner_type: owner_type.to_string(),
            field: field.to_string(),
            sub: sub.to_string(),
            operation,
            quantity,
            unit: unit.to_string(),
            value,
            display_value,
            expression: expression.trim().to_string(),
        });
    }
    out
}
