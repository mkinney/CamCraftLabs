//! What Apply and Rename do, as plain data: which groups become parameters under which names,
//! the `parameters.add` calls and the `parameters.change` calls that set every input of those
//! groups to its parameter (one call, or one per 500 inputs), and the checks that refuse a bad or
//! taken name first.
//! Provenance: our own code against SolidCraft 0.67.0's `parameters.add` (name, expression,
//! unit?) and `parameters.change` (`changes`: existing parameters set together and rebuilt once,
//! all or nothing, at most 500 of them), crates/engine/src/cmd/parameters.rs and
//! crates/doc/src/params.rs (Apache-2.0).

use crate::group::Group;
use crate::names;
use serde_json::{Map, Value, json};

/// Why a request is refused.
#[derive(Debug, Clone, PartialEq)]
pub enum Refusal {
    /// The panel has no scan yet.
    NotScanned,
    /// The design changed since the scan the panel shows.
    Stale,
    /// Nothing to make.
    NoneTicked,
    /// No group with that id.
    NoGroup(String),
    /// Not a name SolidCraft takes.
    BadName(String),
    /// A name the design or another group already has.
    NameTaken(String),
    /// `groups` or `names` of a direct call is not of the shape the entry takes.
    BadSelection(String),
}

impl Refusal {
    /// The refusal in the plugin's language.
    pub fn text(&self) -> String {
        use crate::text::{t, tf};
        match self {
            Refusal::NotScanned => t("status.not_scanned"),
            Refusal::Stale => t("status.stale"),
            Refusal::NoneTicked => t("status.none_ticked"),
            Refusal::NoGroup(g) => tf("error.no_group", &[("group", g)]),
            Refusal::BadName(n) => tf("error.bad_name", &[("name", n)]),
            Refusal::NameTaken(n) => tf("error.name_taken", &[("name", n)]),
            Refusal::BadSelection(v) => tf("error.bad_selection", &[("value", v)]),
        }
    }
}

/// The most inputs that one `parameters.change` sets (SolidCraft 0.67.0 refuses more).
pub const MAX_CHANGES: usize = 500;

/// The calls of one Apply.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    /// The `parameters.add` parameters, one per new parameter.
    pub adds: Vec<Value>,
    /// The `parameters.change` calls: `{"changes": {input parameter: new name}}`, each with at
    /// most [`MAX_CHANGES`] inputs.
    pub changes: Vec<Value>,
    /// Each new parameter's name and how many inputs follow it.
    pub made: Vec<(String, usize)>,
}

impl Plan {
    /// How many inputs follow a new parameter.
    pub fn inputs(&self) -> usize {
        self.made.iter().map(|(_, n)| n).sum()
    }
}

/// The groups that a direct call (an agent, a script, a test) asks for: those in `groups`, each
/// by id or by its proposed name (none or empty: the ticked ones), named by `names`
/// ({id or proposed name: new name}) where it names them. A `groups` that is not a list of texts,
/// or `names` that is not a map of texts, is refused: it never falls back to the ticked groups.
pub fn chosen(params: &Value, groups: &[Group]) -> Result<Vec<(String, String)>, Refusal> {
    let bad = |v: &Value| Refusal::BadSelection(v.to_string());
    let names = match params.get("names") {
        None | Some(Value::Null) => None,
        Some(Value::Object(n)) => {
            if let Some(v) = n.values().find(|v| !v.is_string()) {
                return Err(bad(v));
            }
            Some(n)
        }
        Some(v) => return Err(bad(v)),
    };
    let name_of = |g: &Group| {
        names
            .and_then(|n| n.get(&g.id).or_else(|| n.get(&g.name)))
            .and_then(Value::as_str)
            .map_or_else(|| g.name.clone(), |s| s.trim().to_string())
    };
    let ids: Vec<&str> = match params.get("groups") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(a)) => a
            .iter()
            .map(|v| v.as_str().ok_or_else(|| bad(v)))
            .collect::<Result<_, _>>()?,
        Some(v) => return Err(bad(v)),
    };
    if ids.is_empty() {
        return Ok(groups
            .iter()
            .filter(|g| g.ticked)
            .map(|g| (g.id.clone(), name_of(g)))
            .collect());
    }
    ids.iter()
        .map(|id| {
            let g = groups
                .iter()
                .find(|g| g.id == *id)
                .or_else(|| groups.iter().find(|g| g.name == *id))
                .ok_or_else(|| Refusal::NoGroup((*id).to_string()))?;
            Ok((g.id.clone(), name_of(g)))
        })
        .collect()
}

/// The groups of `chosen` that one Apply makes, and how many are left for another one: the first
/// [`crate::MAX_APPLY`], or fewer when their inputs need more than [`crate::MAX_CHANGE_CALLS`]
/// changes. The first group is always in: alone it leaves the calls of the others free.
pub fn first<'a>(
    chosen: &'a [(String, String)],
    groups: &[Group],
) -> (&'a [(String, String)], usize) {
    let most = crate::MAX_CHANGE_CALLS * MAX_CHANGES;
    let mut inputs = 0;
    let fits = chosen.iter().take(crate::MAX_APPLY).take_while(|(id, _)| {
        let g = groups.iter().find(|g| &g.id == id);
        let before = inputs;
        inputs += g.map_or(0, |g| g.members.len());
        before == 0 || inputs <= most
    });
    let (now, later) = chosen.split_at(fits.count());
    (now, later.len())
}

/// The status line after an Apply of `p` that left `left` chosen groups for another one.
pub fn applied_text(p: &Plan, left: usize) -> String {
    use crate::text::tf;
    let (params, inputs) = (p.made.len().to_string(), p.inputs().to_string());
    if left == 0 {
        return tf(
            "status.applied",
            &[("params", &params), ("inputs", &inputs)],
        );
    }
    tf(
        "status.applied_part",
        &[
            ("params", &params),
            ("inputs", &inputs),
            ("max", &crate::MAX_APPLY.to_string()),
            ("most", &(crate::MAX_CHANGE_CALLS * MAX_CHANGES).to_string()),
            ("left", &left.to_string()),
        ],
    )
}

/// Checks `name` for group `id`: valid, not a name of the design (`taken`), and not the name of
/// another group of `groups`.
pub fn check_name(name: &str, id: &str, groups: &[Group], taken: &[String]) -> Result<(), Refusal> {
    if !names::is_valid(name) {
        return Err(Refusal::BadName(name.to_string()));
    }
    let other = groups.iter().any(|g| g.id != id && g.name == name);
    if other || taken.iter().any(|t| t == name) {
        return Err(Refusal::NameTaken(name.to_string()));
    }
    Ok(())
}

/// The calls that make `chosen` ((group id, name) pairs) parameters of the design, whose
/// parameter names are `taken`.
pub fn plan(
    chosen: &[(String, String)],
    groups: &[Group],
    taken: &[String],
) -> Result<Plan, Refusal> {
    if chosen.is_empty() {
        return Err(Refusal::NoneTicked);
    }
    let mut adds = Vec::new();
    let mut inputs: Vec<(String, Value)> = Vec::new();
    let mut made = Vec::new();
    for (k, (id, name)) in chosen.iter().enumerate() {
        let g = groups
            .iter()
            .find(|g| &g.id == id)
            .ok_or_else(|| Refusal::NoGroup(id.clone()))?;
        if !names::is_valid(name) {
            return Err(Refusal::BadName(name.clone()));
        }
        if taken.iter().any(|t| t == name) || chosen[..k].iter().any(|(_, n)| n == name) {
            return Err(Refusal::NameTaken(name.clone()));
        }
        let mut add = json!({"name": name, "expression": g.expression});
        // An empty unit is sent too: without one SolidCraft makes a bare number a length.
        if let Some(unit) = &g.unit {
            add["unit"] = json!(unit);
        }
        adds.push(add);
        for m in &g.members {
            inputs.push((m.param.clone(), json!(name)));
        }
        made.push((name.clone(), g.members.len()));
    }
    Ok(Plan {
        adds,
        changes: inputs
            .chunks(MAX_CHANGES)
            .map(|c| json!({"changes": c.iter().cloned().collect::<Map<String, Value>>()}))
            .collect(),
        made,
    })
}
