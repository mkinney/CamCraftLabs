//! Grouping: the inputs of one kind with equal values make one group, which becomes one
//! parameter. A group is proposed (ticked) when more than one input uses it or when it is a
//! main size of the part; a single value used once is listed but not ticked. Each group gets a
//! unique, valid name that no parameter of the design has.
//! Provenance: our own code (CamCraftLabs#742).

use crate::names::{self, Stem};
use crate::scan::{Input, Quantity, Source};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};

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
    /// The name and the tick that the scan proposed: what differs from them is the user's.
    pub proposed: (String, bool),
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
        let (name, ticked) = (text(v, "name")?, v.get("ticked")?.as_bool()?);
        Some(Group {
            proposed: (name.clone(), ticked),
            id: text(v, "id")?,
            class: text(v, "class")?,
            quantity: Quantity::from_name(v.get("quantity")?.as_str()?)?,
            name,
            ticked,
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

/// `x` as a key that sorts as the number does (a finite `f64`'s bits, the sign flipped).
fn order(x: f64) -> u64 {
    let b = x.to_bits();
    if b >> 63 == 1 { !b } else { b | 1 << 63 }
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

/// Gives each name once (CamCraftLabs#797, #798). It keeps the used names in a set and the next
/// number of each stem, so many groups of one stem (thousands of fillet radii) are named in one
/// pass, not by searching the whole list from `_2` for each.
pub struct Namer {
    taken: HashSet<String>,
    next: HashMap<String, usize>,
}

impl Namer {
    /// A namer for which the names `taken` are used.
    pub fn new(taken: impl IntoIterator<Item = String>) -> Namer {
        Namer {
            taken: taken.into_iter().collect(),
            next: HashMap::new(),
        }
    }

    /// `stem` made unique among the names used so far, and used from now on: `hole_dia`,
    /// `hole_dia_2`, … The stem is cut so that its number always fits in [`names::MAX_NAME`]:
    /// a 60-byte stem's 1000th name is 59 bytes and `_1000`. Two numbers never give the same name
    /// (`_` and a digit differ where the shorter number starts), so the search ends within one
    /// try more than there are used names; the bound is there all the same.
    pub fn unique(&mut self, stem: &str) -> String {
        let mut base = if names::is_valid(stem) {
            stem.to_string()
        } else {
            format!("p_{}", names::snake(stem))
        };
        base.truncate(names::MAX_NAME - 4);
        let start = self.next.get(&base).copied().unwrap_or(1);
        let mut name = base.clone();
        for k in start..=start + self.taken.len() + 1 {
            name = if k == 1 {
                base.clone()
            } else {
                let number = format!("_{k}");
                let cut = base.len().min(names::MAX_NAME - number.len());
                // The base is ASCII (a valid name or `p_` and snake case), so any cut is a boundary.
                format!("{}{number}", base.get(..cut).unwrap_or(&base))
            };
            if names::is_valid(&name) && !self.taken.contains(&name) {
                self.next.insert(base, k + 1);
                break;
            }
        }
        self.taken.insert(name.clone());
        name
    }
}

/// `stem` made unique among `taken` (the design's names and earlier groups'): `hole_dia`,
/// `hole_dia_2`, …
pub fn unique(stem: &str, taken: &[String]) -> String {
    Namer::new(taken.iter().cloned()).unique(stem)
}

/// The groups of `inputs`, proposed ones first, each named uniquely among `taken` (the names of
/// every parameter of the design) and the earlier groups.
pub fn groups(inputs: &[Input], taken: &[String]) -> Vec<Group> {
    let mut found: Vec<(Stem, Vec<&Input>)> = Vec::new();
    // The groups of each kind and quantity by value (CamCraftLabs#798): an input is compared only
    // with the groups of its kind whose value is within rounding of its own, and joins the first
    // made of them, as a search of every group did.
    let mut of_kind: HashMap<(String, Quantity), BTreeMap<u64, Vec<usize>>> = HashMap::new();
    for i in inputs {
        let s = names::stem_of(i);
        let kind = of_kind.entry((s.class.clone(), i.quantity)).or_default();
        let near = 2e-9 * i.value.abs().max(1.0);
        let first = kind
            .range(order(i.value - near)..=order(i.value + near))
            .flat_map(|(_, ks)| ks)
            .copied()
            .filter(|&k| found[k].1.first().is_some_and(|m| same(m.value, i.value)))
            .min();
        match first {
            Some(k) => found[k].1.push(i),
            None => {
                kind.entry(order(i.value)).or_default().push(found.len());
                found.push((s, vec![i]));
            }
        }
    }
    let ticked = |(s, m): &(Stem, Vec<&Input>)| m.len() > 1 || s.main;
    // Proposed groups first, each part in the order the design lists its inputs.
    found.sort_by_key(|g| !ticked(g));
    let mut names = Namer::new(taken.iter().cloned());
    found
        .iter()
        .enumerate()
        .map(|(k, g)| {
            let (stem, members) = g;
            let name = names.unique(&stem.name);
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
                proposed: (name.clone(), ticked(g)),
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
