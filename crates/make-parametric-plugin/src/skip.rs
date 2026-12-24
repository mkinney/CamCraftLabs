//! What the scan leaves out, and why: an input that is already an expression, a text input (a
//! thread size), a driven (read-only) dimension, an input that does not evaluate, a zero, a sketch
//! with no driving dimension yet, and a feature with no numeric input at all (a mirror, a loft:
//! SolidCraft 0.67.0 defines them by references only, so `parameters.list` has no row for them).
//! The scan reply lists them with a reason, so a kind Make Parametric cannot change is reported,
//! not lost (CamCraftLabs#742).
//! Provenance: our own code against SolidCraft 0.67.0's `parameters.list` reply (its schema in
//! crates/engine/src/schema, Apache-2.0).

use crate::scan::{self, Dim, Feature, Quantity};
use crate::text::t;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

/// Why an input or a feature is not offered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// Its input is already an expression (`wall * 2`, `d3`).
    Expression,
    /// A text input: a thread size, a name.
    Text,
    /// A driven (read-only) sketch dimension.
    Driven,
    /// SolidCraft reports an error for it.
    Error,
    /// Zero: an option that is not used.
    Zero,
    /// The feature fails to build: SolidCraft lets no plugin change it while it does.
    Failing,
    /// A dimension of a sketch that this scan did not read: SolidCraft does not evaluate it (it
    /// is rolled back or suppressed), or the design has more sketches than one scan may ask for.
    NotRead,
    /// A dimension that no sketch lists, though this scan read every sketch.
    UnknownDimension,
    /// A sketch with no driving dimension: it can have numbers, once someone adds one.
    NoDimension,
    /// The feature has no numeric input that an expression sets.
    NoNumericInput,
}

impl Reason {
    /// The reason's id in a reply.
    pub fn code(self) -> &'static str {
        match self {
            Reason::Expression => "expression",
            Reason::Text => "text",
            Reason::Driven => "driven",
            Reason::Error => "error",
            Reason::Zero => "zero",
            Reason::Failing => "failing",
            Reason::NotRead => "not_read",
            Reason::UnknownDimension => "unknown_dimension",
            Reason::NoDimension => "no_dimension",
            Reason::NoNumericInput => "no_numeric_input",
        }
    }

    /// The catalog key of the reason in words.
    pub fn key(self) -> &'static str {
        match self {
            Reason::Expression => "skip.expression",
            Reason::Text => "skip.text",
            Reason::Driven => "skip.driven",
            Reason::Error => "skip.error",
            Reason::Zero => "skip.zero",
            Reason::Failing => "skip.failing",
            Reason::NotRead => "skip.not_read",
            Reason::UnknownDimension => "skip.unknown_dimension",
            Reason::NoDimension => "skip.no_dimension",
            Reason::NoNumericInput => "skip.no_numeric_input",
        }
    }
}

/// One input or feature the scan leaves out.
#[derive(Debug, Clone, PartialEq)]
pub struct Skip {
    /// The feature or sketch, by name.
    pub owner: String,
    /// Its type (`Mirror`, `Hole`).
    pub owner_type: String,
    /// The input's label; empty for a whole feature.
    pub field: String,
    /// The input's parameter; empty for a whole feature.
    pub param: String,
    pub reason: Reason,
}

impl Skip {
    pub fn to_json(&self) -> Value {
        json!({
            "owner": self.owner, "type": self.owner_type, "field": self.field,
            "param": self.param, "reason": self.reason.code(),
            "why": t(self.reason.key()),
        })
    }
}

/// Why a `parameters.list` row is not an input, or `None` when it is one or is not a feature's or
/// a sketch's (a user parameter).
fn reason_of(r: &Value) -> Option<Reason> {
    let text = |k: &str| r.get(k).and_then(Value::as_str).unwrap_or_default();
    if !matches!(text("source"), "feature" | "sketch" | "driven") {
        return None;
    }
    let present = |k: &str| r.get(k).is_some_and(|e| !e.is_null());
    let reason = if present("text") || Quantity::of_unit(text("unit")).is_none() {
        Reason::Text
    } else if r.get("read_only").and_then(Value::as_bool) == Some(true) {
        Reason::Driven
    } else if present("error") || r.get("value").and_then(Value::as_f64).is_none() {
        Reason::Error
    } else if !scan::is_plain(text("expression")) {
        Reason::Expression
    } else if r.get("value").and_then(Value::as_f64) == Some(0.0) {
        Reason::Zero
    } else {
        return None;
    };
    Some(reason)
}

/// What the scan of a design leaves out: each feature or sketch input of `list` (a
/// `parameters.list` reply) that is not a plain number, then each feature of `features` that no
/// row belongs to: a sketch of `unread` was not read, another sketch has no driving dimension yet,
/// and any other feature has no numeric input.
pub fn skipped(
    list: &Value,
    features: &[Feature],
    dims: &HashMap<String, Dim>,
    unread: &HashSet<&str>,
) -> Vec<Skip> {
    let kind_of: HashMap<&str, &str> = features
        .iter()
        .map(|f| (f.name.as_str(), f.kind.as_str()))
        .collect();
    let failing = scan::failing(features);
    let mut owners: HashSet<String> = HashSet::new();
    let mut out = Vec::new();
    for r in scan::rows(list) {
        let text = |k: &str| r.get(k).and_then(Value::as_str).unwrap_or_default();
        let name = text("name");
        let dim = dims.get(name);
        let owner = match (text("feature"), dim) {
            ("", Some(d)) => d.sketch.clone(),
            (f, _) => f.to_string(),
        };
        // The machinability plugin's drawn vise jaws are no part of the design
        // (CamCraftLabs#1085): they are listed nowhere, and undo or the next Show jaws takes
        // them away, so they are not a reason the person must act on.
        if owner.starts_with(machinability::jaws::prefix()) {
            continue;
        }
        if !owner.is_empty() {
            owners.insert(owner.clone());
        }
        let reason = match reason_of(r) {
            Some(reason) => reason,
            None if failing.contains(owner.as_str()) => Reason::Failing,
            None if text("source") == "sketch" && dim.is_none() => {
                if unread.is_empty() {
                    Reason::UnknownDimension
                } else {
                    Reason::NotRead
                }
            }
            None => continue,
        };
        let field = match dim {
            Some(d) if text("source") != "feature" => d.kind.clone(),
            _ => text("input").to_string(),
        };
        let owner_type = kind_of.get(owner.as_str()).copied().unwrap_or_default();
        out.push(Skip {
            owner_type: owner_type.to_string(),
            owner,
            field,
            param: name.to_string(),
            reason,
        });
    }
    out.extend(
        features
            .iter()
            .filter(|f| {
                !f.name.starts_with(machinability::jaws::prefix()) && !owners.contains(&f.name)
            })
            .map(|f| Skip {
                owner: f.name.clone(),
                owner_type: f.kind.clone(),
                field: String::new(),
                param: String::new(),
                reason: if unread.contains(f.name.as_str()) {
                    Reason::NotRead
                } else if scan::is_sketch(&f.kind) {
                    Reason::NoDimension
                } else {
                    Reason::NoNumericInput
                },
            }),
    );
    out
}
