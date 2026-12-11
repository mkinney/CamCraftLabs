//! Machine travel by maker and model (CamCraftLabs#276): the X, Y and Z stroke of each mill and
//! router of data/machinability/machines.json, for `--machine`, MCP `machine` and the page's picker.
//! Provenance: the makers' published specifications (sources and dates in machines.json); the
//! machine list and file names are CamCraft's assets/machines (Apache-2.0), see
//! docs/decisions/276-machine-travel.md.

use crate::coolant::Coolant;
use serde::{Deserialize, Serialize};

const MACHINES_JSON: &str = include_str!("../../../data/machinability/machines.json");

/// Millimetres in an inch.
pub const MM_PER_INCH: f64 = 25.4;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Machine {
    /// CamCraft's machine file name without `.mch`, or our own id when CamCraft has no file.
    pub id: String,
    pub maker: String,
    pub model: String,
    /// `mill` or `router`.
    pub kind: String,
    /// The stroke of X, Y and Z in mm.
    pub travel_mm: [f64; 3],
    /// The units the maker publishes the travel in: `in` or `mm`.
    pub units: String,
    /// The travel as the maker writes it.
    pub published: String,
    /// Where the travel comes from (the maker's page, a manual, or a reseller listing).
    pub source: String,
    /// The date the source was read.
    pub read: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub camcraft_file: Option<String>,
    /// Max minus min of each axis in CamCraft's file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub camcraft_span_mm: Option<[f64; 3]>,
    /// `same`, `half` (the file models the axis around home) or `differs`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub camcraft_check: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The coolant the machine comes with, only where the maker's data says it (CamCraftLabs#290);
    /// a pick of the machine fills the coolant setting with it. None: the setting is left as chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coolant: Option<Coolant>,
    /// Where `coolant` comes from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coolant_source: Option<String>,
}

/// The coolant of the settings: the one the user gave, else the picked machine's when its data
/// names one, else the default (flood).
pub fn coolant_for(machine: Option<Coolant>, given: Option<Coolant>) -> Coolant {
    given.or(machine).unwrap_or_default()
}

/// A CamCraft machine file that is not in the list, and why.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeftOut {
    pub camcraft_file: String,
    pub why: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Table {
    /// The issue comment with the spec-sheet research.
    pub research: String,
    pub camcraft_commit: String,
    pub machines: Vec<Machine>,
    pub left_out: Vec<LeftOut>,
}

/// The whole table of machines.json.
pub fn table() -> Result<Table, String> {
    serde_json::from_str(MACHINES_JSON).map_err(|e| format!("machinability machines.json: {e}"))
}

/// All machines, in the order of machines.json (by maker).
pub fn all() -> Result<Vec<Machine>, String> {
    Ok(table()?.machines)
}

fn words(t: &str) -> Vec<String> {
    t.to_lowercase()
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// True when every word of `query` is in the maker, model or id ("770" finds the Tormach 770s).
pub fn matches(m: &Machine, query: &str) -> bool {
    let hay = format!("{} {} {}", m.maker, m.model, m.id).to_lowercase();
    words(query).iter().all(|w| hay.contains(w.as_str()))
}

/// The machines that match `query` (all for an empty query).
pub fn search(query: &str) -> Result<Vec<Machine>, String> {
    Ok(all()?.into_iter().filter(|m| matches(m, query)).collect())
}

/// The machine with this id (case ignored, `.mch` allowed), or the one machine that `query`
/// matches. Several matches or none is an error that names them.
pub fn lookup(query: &str) -> Result<Machine, String> {
    let key = query.trim().to_lowercase();
    let key = key.strip_suffix(".mch").unwrap_or(&key);
    let list = all()?;
    if let Some(m) = list.iter().find(|m| m.id == key) {
        return Ok(m.clone());
    }
    let found: Vec<&Machine> = list.iter().filter(|m| matches(m, key)).collect();
    match found.as_slice() {
        [one] => Ok((*one).clone()),
        [] => Err(format!(
            "machine '{query}': not known; `machinability machines` lists them"
        )),
        many => Err(format!(
            "machine '{query}': {} machines match, give one id: {}",
            many.len(),
            many.iter()
                .map(|m| m.id.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// A length for people: at most 2 decimals, no trailing zeros (13.25, 7.5, 14).
pub fn short(x: f64) -> String {
    let t = format!("{x:.2}");
    t.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// `355.6 x 190.5 x 336.55 mm (14 x 7.5 x 13.25 in)`.
pub fn travel_text(m: &Machine) -> String {
    let mm: Vec<String> = m.travel_mm.iter().map(|x| short(*x)).collect();
    let inch: Vec<String> = m.travel_mm.iter().map(|x| short(x / MM_PER_INCH)).collect();
    format!("{} mm ({} in)", mm.join(" x "), inch.join(" x "))
}

/// One line of `machinability machines`.
pub fn line(m: &Machine) -> String {
    format!(
        "{:<38} {} {} ({}): {}",
        m.id,
        m.maker,
        m.model,
        m.kind,
        travel_text(m)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_given_coolant_wins_then_the_machine_then_flood() {
        assert_eq!(coolant_for(None, None), Coolant::Flood);
        assert_eq!(coolant_for(Some(Coolant::Mist), None), Coolant::Mist);
        assert_eq!(
            coolant_for(Some(Coolant::Mist), Some(Coolant::Dry)),
            Coolant::Dry
        );
        assert_eq!(coolant_for(None, Some(Coolant::Air)), Coolant::Air);
    }

    #[test]
    fn a_machine_reads_its_coolant_when_the_data_gives_one() {
        let j = r#"{"id":"x","maker":"M","model":"X","kind":"mill","travel_mm":[1,2,3],"units":"mm","published":"1 x 2 x 3 mm","source":"s","read":"2026-12-11","coolant":"mist","coolant_source":"the maker's page"}"#;
        let m: Machine = serde_json::from_str(j).expect("machine");
        assert_eq!(m.coolant, Some(Coolant::Mist));
        let out = serde_json::to_value(&m).expect("json");
        assert_eq!(out["coolant"], "mist");
        let plain: Machine = serde_json::from_str(&j.replace(
            r#","coolant":"mist","coolant_source":"the maker's page""#,
            "",
        ))
        .expect("machine");
        assert_eq!(plain.coolant, None);
        assert!(
            serde_json::to_value(&plain)
                .expect("json")
                .get("coolant")
                .is_none()
        );
    }

    #[test]
    fn short_lengths() {
        assert_eq!(short(14.0), "14");
        assert_eq!(short(7.5), "7.5");
        assert_eq!(short(13.25), "13.25");
        assert_eq!(short(336.55), "336.55");
    }
}
