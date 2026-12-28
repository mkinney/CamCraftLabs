//! The value tables of the mold tool: processes, materials and machines (data/mold/*.json), every
//! value with its source id (data/mold/rules.json `sources`) and page, and the pour check of a
//! metal into a silicone mold (CamCraftLabs#226 sub-issue 1), with the choice of the silicone
//! for a metal and the refusal of a metal no cited silicone is rated above (CamCraftLabs#236).
//! Provenance: our own schema and checks; the values and their sources are in the data.

use crate::catalog::{f0, tr};
use crate::rules::{Rules, is_web};
use machinability::named::{self, Found, Named};
use serde::Deserialize;
use std::collections::BTreeMap;

/// One value of a table: a number or range with its unit, or a text, with its source and page.
/// A value that no source gives yet names its open question instead and is not checked.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Value {
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    /// Source id in rules.json `sources`.
    #[serde(default)]
    pub src: Option<String>,
    /// Printed page, `PDF p. N`, or for a web page its section and the date it was read.
    #[serde(default)]
    pub page: Option<String>,
    pub checked: bool,
    /// Open question id in rules.json `open_questions`, when no checked source gives the value.
    #[serde(default)]
    pub open: Option<String>,
}

impl Value {
    /// The upper end of the value in degrees Celsius, when its unit is C or F.
    pub fn max_celsius(&self) -> Option<f64> {
        let v = self.max.or(self.min)?;
        match self.unit.as_deref() {
            Some("C") => Some(v),
            Some("F") => Some((v - 32.0) * 5.0 / 9.0),
            _ => None,
        }
    }

    /// True when the value holds a number or a text from a source (not only an open question).
    pub fn is_known(&self) -> bool {
        self.open.is_none() && (self.min.is_some() || self.max.is_some() || self.text.is_some())
    }
}

/// One row of a table: a process, a material or a machine.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub name: String,
    /// process; plastic, metal, epoxy, silicone, resin, elastomer; machine.
    pub kind: String,
    /// Plastics: amorphous, semicrystalline or filled (CamCraftLabs#649).
    #[serde(default)]
    pub family: Option<String>,
    pub values: BTreeMap<String, Value>,
    /// Plastics: the grade carries glass fibre (CamCraftLabs#613: MOLD-HOLE-EDGE is costly).
    #[serde(default)]
    pub glass_filled: bool,
    /// Processes: the rule ids that apply, filled from the `processes` of each rule.
    #[serde(default)]
    pub rules: Vec<String>,
    /// Processes: the materials (ids of materials.json) that the process takes.
    #[serde(default)]
    pub materials: Vec<String>,
    /// Processes: the materials that the process refuses, with the check that refuses them.
    #[serde(default)]
    pub refused: Vec<String>,
    /// Processes: the mold materials (ids of materials.json) of the process.
    #[serde(default)]
    pub mold_materials: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Table {
    pub version: u32,
    pub note: String,
    /// Machines: the default row, if the owner has chosen one.
    #[serde(default)]
    pub default: Option<String>,
    /// Machines: the open question that holds the default while it is not chosen.
    #[serde(default)]
    pub default_open: Option<String>,
    pub rows: BTreeMap<String, Row>,
}

pub const KINDS: [&str; 9] = [
    "process",
    "plastic",
    "metal",
    "epoxy",
    "silicone",
    "resin",
    "machine",
    "crucible",
    "elastomer",
];

/// The name of the row `id` of `table`, or `id` when the table does not know it (CamCraftLabs#1503:
/// a refusal names what the dialog shows, not the id of the data).
pub fn name_of(table: &Table, id: &str) -> String {
    table
        .rows
        .get(id)
        .map_or(id.to_string(), |r| r.name.clone())
}

/// The names of `ids` of `table`, in their order, joined with ", " (CamCraftLabs#1503).
pub fn names_of(table: &Table, ids: &[impl AsRef<str>]) -> String {
    ids.iter()
        .map(|id| name_of(table, id.as_ref()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The id of the row of `table` that `asked` names, by its id or by the name that [`names_of`]
/// offers (CamCraftLabs#1503, the rule of `machinability::named`); none when no row or several do.
pub fn find_id(table: &Table, asked: &str) -> Option<String> {
    let rows: Vec<Named> = table
        .rows
        .iter()
        .map(|(id, r)| Named {
            id,
            name: &r.name,
            also: &[],
        })
        .collect();
    match named::find(asked, &rows) {
        Found::One(id) => Some(id),
        Found::Several(_) | Found::Nothing => None,
    }
}

/// [`find_id`], or `asked` in lower case when the table does not know it: its reader refuses it.
pub fn id_in(table: &Table, asked: &str) -> String {
    find_id(table, asked).unwrap_or_else(|| asked.trim().to_ascii_lowercase())
}

/// The table `name` (`materials.json`), its names and worded values in the user's language.
pub fn parse_table(name: &str, json: &str) -> Result<Table, String> {
    let key = name.strip_suffix(".json").unwrap_or(name);
    machinability::data_texts::parse(&crate::data_texts::TABLE, key, json)
        .map_err(|e| tr!("data.parse", name = name, e = e))
}

pub fn processes() -> Result<Table, String> {
    let mut t = parse_table("processes.json", crate::PROCESSES_JSON)?;
    // Each rule names its processes; the list of a process is made from them (CamCraftLabs#695).
    for (id, rule) in crate::rules::rules()?.rules {
        for process in &rule.processes {
            t.rows
                .get_mut(process)
                .ok_or(tr!("data.process", id = id, process = process))?
                .rules
                .push(id.clone());
        }
    }
    Ok(t)
}

pub fn materials() -> Result<Table, String> {
    parse_table("materials.json", crate::MATERIALS_JSON)
}

pub fn machines() -> Result<Table, String> {
    let mut t = parse_table("machines.json", crate::MACHINES_JSON)?;
    machinability::data_texts::fill(
        &tr!("data.machines"),
        &mut t.rows,
        crate::collected::MACHINES,
        &crate::data_texts::MACHINE,
    )?;
    Ok(t)
}

pub fn crucibles() -> Result<Table, String> {
    parse_table("crucibles.json", crate::CRUCIBLES_JSON)
}

fn check_value(at: &str, v: &Value, rules: &Rules, out: &mut Vec<String>) {
    if let Some(q) = &v.open {
        if !rules.open_questions.contains_key(q) {
            out.push(tr!("data.question", at = at, q = q));
        }
        if v.checked {
            out.push(tr!("data.held", at = at));
        }
        return;
    }
    if !v.is_known() {
        out.push(tr!("data.empty", at = at));
    }
    if (v.min.is_some() || v.max.is_some()) && v.unit.is_none() {
        out.push(tr!("data.unit", at = at));
    }
    if let (Some(lo), Some(hi)) = (v.min, v.max)
        && lo > hi
    {
        out.push(tr!("data.range", at = at, lo = lo, hi = hi));
    }
    let Some(src) = &v.src else {
        out.push(tr!("data.source_missing", at = at));
        return;
    };
    let Some(entry) = rules.sources.get(src) else {
        out.push(tr!("data.source_unknown", at = at, src = src));
        return;
    };
    let page = v.page.as_deref().unwrap_or("").trim();
    if page.is_empty() {
        out.push(tr!("data.page", at = at));
    } else if is_web(&entry.cite) && !page.contains("read 20") {
        out.push(tr!("data.web", at = at));
    }
    if !v.checked {
        out.push(tr!("data.unchecked", at = at, src = src));
    }
}

/// Problems with a value table: every value has a known source and page and is checked, or
/// names an open question and is not checked; rows have a known kind; a missing default names
/// an open question.
pub fn check_table(name: &str, t: &Table, rules: &Rules) -> Vec<String> {
    let mut out = Vec::new();
    match (&t.default, &t.default_open) {
        (Some(d), _) if !t.rows.contains_key(d) => {
            out.push(tr!("data.default", name = name, d = d))
        }
        (None, Some(q)) if !rules.open_questions.contains_key(q) => {
            out.push(tr!("data.default_question", name = name, q = q))
        }
        _ => {}
    }
    for (id, row) in &t.rows {
        if !KINDS.contains(&row.kind.as_str()) {
            out.push(tr!("data.kind", name = name, id = id, kind = row.kind));
        }
        if row.values.is_empty() {
            out.push(tr!("data.values", name = name, id = id));
        }
        for (key, v) in &row.values {
            check_value(&format!("{name} {id}.{key}"), v, rules, &mut out);
        }
        for r in &row.rules {
            if !rules.rules.contains_key(r) {
                out.push(tr!("data.rule", name = name, id = id, r = r));
            }
        }
    }
    out
}

/// Whether a metal may be poured into a silicone mold: the metal needs a pour temperature from
/// a checked source (and so does the silicone's rating), the pour must stay below the silicone's rated temperature, and so must the top of
/// the metal's melting range (an alloy still melting at the rating cannot be poured below it).
/// No source gives a safety margin (OPEN-PEWTER-MARGIN), so none is added. Returns the gap in
/// degrees Celsius between the rating and the pour.
pub fn pour_check(metal: &Row, mold: &Row) -> Result<f64, String> {
    let rating = rating(mold).ok_or_else(|| tr!("data.no_rating", name = mold.name))?;
    let pour = metal
        .values
        .get("pour")
        .filter(|v| v.is_known() && v.checked)
        .and_then(Value::max_celsius)
        .ok_or_else(|| tr!("data.no_pour", name = metal.name))?;
    if pour >= rating {
        return Err(tr!(
            "data.pour",
            metal = metal.name,
            mold = mold.name,
            pour = f0(pour),
            rating = f0(rating)
        ));
    }
    if let Some(melt) = metal
        .values
        .get("melting")
        .filter(|v| v.is_known())
        .and_then(Value::max_celsius)
        && melt >= rating
    {
        return Err(tr!(
            "data.melt",
            metal = metal.name,
            mold = mold.name,
            melt = f0(melt),
            rating = f0(rating)
        ));
    }
    Ok(rating - pour)
}

/// The rated temperature of a silicone row in C, when a checked source gives it.
fn rating(row: &Row) -> Option<f64> {
    row.values
        .get("service")
        .filter(|v| v.is_known() && v.checked)
        .and_then(Value::max_celsius)
}

/// The silicone of a silicone process for a metal (CamCraftLabs#236): the first mold material
/// of the process that passes `pour_check`, with the gap of its rating over the pour. A metal
/// that melts at or above the rating of every silicone of the material table is refused until a
/// silicone rated above its melting range is cited (Zamak 3 melts up to 387 C, Nyrstar; Mold
/// Max 60 is rated 560 F, about 293 C; research file section 3 and OPEN-ZAMAK-GRAVITY).
pub fn silicone_for_metal(
    process: &Row,
    metal_id: &str,
    metal: &Row,
    materials: &Table,
) -> Result<(String, f64), String> {
    let melt = metal
        .values
        .get("melting")
        .filter(|v| v.is_known())
        .and_then(Value::max_celsius);
    let best = materials
        .rows
        .values()
        .filter(|r| r.kind == "silicone")
        .filter_map(|r| Some((r, rating(r)?)))
        .max_by(|a, b| a.1.total_cmp(&b.1));
    if let Some(melt) = melt
        && best.is_none_or(|(_, r)| r <= melt)
    {
        let zinc = metal_id.starts_with("zamak") || metal_id.starts_with("za-");
        return Err(tr!(
            "data.refused_melt",
            metal = metal.name,
            melt = f0(melt),
            best = best.map_or_else(
                || tr!("data.no_silicone_rating"),
                |(r, t)| tr!("data.highest", name = r.name, temperature = f0(t))
            ),
            question = if zinc {
                tr!("data.zamak_question")
            } else {
                String::new()
            }
        ));
    }
    let mut why = Vec::new();
    for id in &process.mold_materials {
        let Some(mold) = materials.rows.get(id).filter(|r| r.kind == "silicone") else {
            continue;
        };
        match pour_check(metal, mold) {
            Ok(gap) => return Ok((id.clone(), gap)),
            Err(e) => why.push(e),
        }
    }
    Err(tr!(
        "data.refused",
        metal = metal.name,
        why = if why.is_empty() {
            tr!("data.no_silicone", process = process.name)
        } else {
            why.join("; ")
        }
    ))
}
