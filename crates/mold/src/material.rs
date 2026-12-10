//! The plastics of the part checks (data/mold/materials.json): wall range and strippable undercut.
//! Provenance: numbers from docs/decisions/226-mold-research.md, section 5.1, with their sources.

use serde::Deserialize;
use std::collections::BTreeMap;

const MATERIALS_JSON: &str = include_str!("../../../data/mold/materials.json");

/// The material when none is given.
pub const DEFAULT: &str = "pp";

#[derive(Debug, Clone, Deserialize)]
pub struct Material {
    pub name: String,
    /// Thinnest and thickest wall, in mm.
    pub wall_mm: [f64; 2],
    /// The largest strippable undercut, in per cent (the part must stay below it).
    pub strip_pct: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Cited {
    pub source: String,
    pub page: String,
    pub source_checked: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Sources {
    pub wall_mm: Cited,
    pub strip_pct: Cited,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Table {
    pub default: String,
    pub sources: Sources,
    pub materials: BTreeMap<String, Material>,
}

pub fn table() -> Result<Table, String> {
    serde_json::from_str(MATERIALS_JSON).map_err(|e| format!("mold materials.json: {e}"))
}

/// The material with this id (case does not matter).
pub fn lookup(id: &str) -> Result<(String, Material), String> {
    let t = table()?;
    let key = id.trim().to_ascii_lowercase();
    match t.materials.get(&key) {
        Some(m) => Ok((key, m.clone())),
        None => Err(format!(
            "material '{id}': use one of {}",
            t.materials.keys().cloned().collect::<Vec<_>>().join(", ")
        )),
    }
}

/// Problems with the table: ranges that are not ranges, limits that are not above 0.
pub fn check_table(t: &Table) -> Vec<String> {
    let mut out = Vec::new();
    if !t.materials.contains_key(&t.default) {
        out.push(format!("default '{}' is not a material", t.default));
    }
    for (id, m) in &t.materials {
        let [lo, hi] = m.wall_mm;
        if !(lo > 0.0 && hi > lo) {
            out.push(format!("{id}: wall_mm [{lo}, {hi}] is not a range above 0"));
        }
        if !(m.strip_pct > 0.0 && m.strip_pct < 100.0) {
            out.push(format!("{id}: strip_pct {} is not a per cent", m.strip_pct));
        }
    }
    for (what, c) in [
        ("wall_mm", &t.sources.wall_mm),
        ("strip_pct", &t.sources.strip_pct),
    ] {
        if c.source.trim().is_empty() || c.page.trim().is_empty() {
            out.push(format!("sources.{what}: no source or page"));
        }
    }
    out
}
