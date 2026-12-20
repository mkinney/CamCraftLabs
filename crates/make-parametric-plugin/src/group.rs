//! Grouping: the inputs of one kind with equal values make one group, which becomes one
//! parameter. A group is proposed (ticked) when more than one input uses it or when it is a
//! main size of the part; a single value used once is listed but not ticked. Each group gets a
//! unique, valid name that no parameter of the design has.
//! Provenance: our own code (CamCraftLabs#742).

use crate::names::{self, Stem};
use crate::scan::{Input, Quantity, Source};
use serde_json::{Value, json};

/// One input of a group: what `parameters.change` sets, and where it is.
#[derive(Debug, Clone, PartialEq)]
pub struct Member {
    pub param: String,
    pub owner: String,
    pub field: String,
    pub sketch: bool,
    /// Its expression at the scan.
    pub expression: String,
}

/// Equal values of one kind: one parameter to be.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    /// `g1`, `g2`, … in the order of the list.
    pub id: String,
    /// The kind of number.
    pub class: String,
    /// What it measures: a length, an angle or a count.
    pub quantity: Quantity,
    /// The name it gets.
    pub name: String,
    pub ticked: bool,
    /// The value in mm or degrees.
    pub value: f64,
    /// The value as the panel shows it: `6.6 mm`.
    pub display: String,
    /// The expression of the parameter to make.
    pub expression: String,
    /// Its unit: empty for a count or a factor, `None` when the expression has its own.
    pub unit: Option<String>,
    pub members: Vec<Member>,
}

impl Group {
    /// The features and sketches that use it, each once, in order.
    pub fn owners(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for m in &self.members {
            if !out.contains(&m.owner.as_str()) {
                out.push(&m.owner);
            }
        }
        out
    }

    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id, "class": self.class, "quantity": self.quantity.as_str(),
            "name": self.name, "ticked": self.ticked,
            "value": self.value, "display": self.display, "expression": self.expression,
            "unit": self.unit,
            "members": self.members.iter().map(|m| json!({
                "param": m.param, "owner": m.owner, "field": m.field, "sketch": m.sketch,
                "expression": m.expression,
            })).collect::<Vec<_>>(),
        })
    }

    pub fn from_json(v: &Value) -> Option<Group> {
        let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).map(String::from);
        let members = v
            .get("members")?
            .as_array()?
            .iter()
            .map(|m| {
                Some(Member {
                    param: text(m, "param")?,
                    owner: text(m, "owner")?,
                    field: text(m, "field")?,
                    sketch: m.get("sketch")?.as_bool()?,
                    expression: text(m, "expression")?,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Group {
            id: text(v, "id")?,
            class: text(v, "class")?,
            quantity: Quantity::from_name(v.get("quantity")?.as_str()?)?,
            name: text(v, "name")?,
            ticked: v.get("ticked")?.as_bool()?,
            value: v.get("value")?.as_f64()?,
            display: text(v, "display")?,
            expression: text(v, "expression")?,
            unit: text(v, "unit"),
            members,
        })
    }
}

/// Two values are one when they differ by no more than rounding.
fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

/// A number as the panel writes it: no trailing zeros, at most six decimals.
pub fn number(x: f64) -> String {
    let s = format!("{x:.6}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

/// The parameter's expression and unit from its first input: the number as written, with the
/// input's unit unless the expression has its own. A count gets the empty unit: SolidCraft makes
/// a bare number given no unit a length, and a count input refuses a length.
fn expression_of(i: &Input) -> (String, Option<String>) {
    let has_unit = i
        .expression
        .trim_end()
        .ends_with(|c: char| c.is_ascii_alphabetic() || c == '°');
    let unit = if i.quantity == Quantity::Unitless {
        Some(String::new())
    } else if has_unit {
        None
    } else {
        Some(i.unit.clone())
    };
    (i.expression.clone(), unit)
}

/// `stem` made unique among `taken` (the design's names and earlier groups'): `hole_dia`,
/// `hole_dia_2`, …
pub fn unique(stem: &str, taken: &[String]) -> String {
    let mut base = if names::is_valid(stem) {
        stem.to_string()
    } else {
        format!("p_{}", names::snake(stem))
    };
    base.truncate(names::MAX_NAME - 4);
    let free = |n: &str| names::is_valid(n) && !taken.iter().any(|t| t == n);
    if free(&base) {
        return base;
    }
    (2..)
        .map(|k| format!("{base}_{k}"))
        .find(|n| free(n))
        .unwrap_or(base)
}

/// The groups of `inputs`, proposed ones first, each named uniquely among `taken` (the names of
/// every parameter of the design) and the earlier groups.
pub fn groups(inputs: &[Input], taken: &[String]) -> Vec<Group> {
    let mut found: Vec<(Stem, Vec<&Input>)> = Vec::new();
    for i in inputs {
        let s = names::stem_of(i);
        match found.iter_mut().find(|(g, members)| {
            g.class == s.class
                && members[0].quantity == i.quantity
                && same(members[0].value, i.value)
        }) {
            Some((_, members)) => members.push(i),
            None => found.push((s, vec![i])),
        }
    }
    let ticked = |(s, m): &(Stem, Vec<&Input>)| m.len() > 1 || s.main;
    // Proposed groups first, each part in the order the design lists its inputs.
    found.sort_by_key(|g| !ticked(g));
    let mut names: Vec<String> = taken.to_vec();
    found
        .iter()
        .enumerate()
        .map(|(k, g)| {
            let (stem, members) = g;
            let name = unique(&stem.name, &names);
            names.push(name.clone());
            let first = members[0];
            let (expression, unit) = expression_of(first);
            let display = match first.unit.as_str() {
                "" => number(first.display_value),
                u => format!("{} {u}", number(first.display_value)),
            };
            Group {
                id: format!("g{}", k + 1),
                class: stem.class.clone(),
                quantity: first.quantity,
                name,
                ticked: ticked(g),
                value: first.value,
                display,
                expression,
                unit,
                members: members
                    .iter()
                    .map(|i| Member {
                        param: i.param.clone(),
                        owner: i.owner.clone(),
                        field: i.field.clone(),
                        sketch: i.source == Source::Sketch,
                        expression: i.expression.clone(),
                    })
                    .collect(),
            }
        })
        .collect()
}
