//! The value tables of the mold tool: processes, materials and machines (data/mold/*.json), every
//! value with its source id (data/mold/rules.json `sources`) and page, and the pour check of a
//! metal into a silicone mold (CamCraftLabs#226 sub-issue 1), with the choice of the silicone
//! for a metal and the refusal of a metal no cited silicone is rated above (CamCraftLabs#236).
//! Provenance: our own schema and checks; the values and their sources are in the data.

use crate::rules::{Rules, is_web};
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

pub fn parse_table(name: &str, json: &str) -> Result<Table, String> {
    serde_json::from_str(json).map_err(|e| format!("mold {name}: {e}"))
}

pub fn processes() -> Result<Table, String> {
    let mut t = parse_table("processes.json", crate::PROCESSES_JSON)?;
    // Each rule names its processes; the list of a process is made from them (CamCraftLabs#695).
    for (id, rule) in crate::rules::rules()?.rules {
        for process in &rule.processes {
            t.rows
                .get_mut(process)
                .ok_or(format!("{id}: unknown process {process}"))?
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
    machinability::rules::fill("mold machines", &mut t.rows, crate::collected::MACHINES)?;
    Ok(t)
}

pub fn crucibles() -> Result<Table, String> {
    parse_table("crucibles.json", crate::CRUCIBLES_JSON)
}

fn check_value(at: &str, v: &Value, rules: &Rules, out: &mut Vec<String>) {
    if let Some(q) = &v.open {
        if !rules.open_questions.contains_key(q) {
            out.push(format!("{at}: unknown open question {q}"));
        }
        if v.checked {
            out.push(format!(
                "{at}: a value held by an open question cannot be checked"
            ));
        }
        return;
    }
    if !v.is_known() {
        out.push(format!("{at}: no number, text or open question"));
    }
    if (v.min.is_some() || v.max.is_some()) && v.unit.is_none() {
        out.push(format!("{at}: a number without a unit"));
    }
    if let (Some(lo), Some(hi)) = (v.min, v.max)
        && lo > hi
    {
        out.push(format!("{at}: min {lo} above max {hi}"));
    }
    let Some(src) = &v.src else {
        out.push(format!("{at}: no source"));
        return;
    };
    let Some(entry) = rules.sources.get(src) else {
        out.push(format!("{at}: unknown source {src}"));
        return;
    };
    let page = v.page.as_deref().unwrap_or("").trim();
    if page.is_empty() {
        out.push(format!("{at}: no page"));
    } else if is_web(&entry.cite) && !page.contains("read 20") {
        out.push(format!(
            "{at}: a web page needs its section and the date it was read"
        ));
    }
    if !v.checked {
        out.push(format!("{at}: source {src} is not checked"));
    }
}

/// Problems with a value table: every value has a known source and page and is checked, or
/// names an open question and is not checked; rows have a known kind; a missing default names
/// an open question.
pub fn check_table(name: &str, t: &Table, rules: &Rules) -> Vec<String> {
    let mut out = Vec::new();
    match (&t.default, &t.default_open) {
        (Some(d), _) if !t.rows.contains_key(d) => out.push(format!("{name}: unknown default {d}")),
        (None, Some(q)) if !rules.open_questions.contains_key(q) => {
            out.push(format!("{name}: unknown open question {q}"))
        }
        _ => {}
    }
    for (id, row) in &t.rows {
        if !KINDS.contains(&row.kind.as_str()) {
            out.push(format!("{name} {id}: unknown kind {}", row.kind));
        }
        if row.values.is_empty() {
            out.push(format!("{name} {id}: no values"));
        }
        for (key, v) in &row.values {
            check_value(&format!("{name} {id}.{key}"), v, rules, &mut out);
        }
        for r in &row.rules {
            if !rules.rules.contains_key(r) {
                out.push(format!("{name} {id}: unknown rule {r}"));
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
    let rating =
        rating(mold).ok_or_else(|| format!("{}: no rated temperature from a source", mold.name))?;
    let pour = metal
        .values
        .get("pour")
        .filter(|v| v.is_known() && v.checked)
        .and_then(Value::max_celsius)
        .ok_or_else(|| format!("{}: no pour temperature from a source", metal.name))?;
    if pour >= rating {
        return Err(format!(
            "{}: pour {pour:.0} C is not below the rating of {} ({rating:.0} C)",
            metal.name, mold.name
        ));
    }
    if let Some(melt) = metal
        .values
        .get("melting")
        .filter(|v| v.is_known())
        .and_then(Value::max_celsius)
        && melt >= rating
    {
        return Err(format!(
            "{}: melts up to {melt:.0} C, not below the rating of {} ({rating:.0} C)",
            metal.name, mold.name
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
        return Err(format!(
            "{} into silicone is refused: it melts up to {melt:.0} C and no silicone in materials.json is rated above that ({}); a silicone rated above {melt:.0} C must be cited first{}",
            metal.name,
            best.map_or("none has a rating from a source".into(), |(r, t)| format!(
                "the highest is {} at {t:.0} C",
                r.name
            )),
            if zinc { " (OPEN-ZAMAK-GRAVITY)" } else { "" }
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
    Err(format!(
        "{} into silicone is refused: {}",
        metal.name,
        if why.is_empty() {
            format!("{} has no silicone mold material", process.name)
        } else {
            why.join("; ")
        }
    ))
}
