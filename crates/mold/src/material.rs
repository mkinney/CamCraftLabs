//! The plastics of the part check (CamCraftLabs#232): wall range and strippable undercut, read
//! from the plastic rows of the material table of CamCraftLabs#231 (data/mold/materials.json,
//! values `wall` and `strip_undercut`, each with its source and page).
//! Provenance: our own code; the numbers and their sources are in the data, from
//! docs/decisions/226-mold-research.md, section 5.1.

use crate::data::{Row, Table, Value, materials};

/// The material when none is given.
pub const DEFAULT: &str = "pp";

/// The row kind of the materials that the part check takes.
pub const KIND: &str = "plastic";

#[derive(Debug, Clone)]
pub struct Material {
    pub name: String,
    /// Thinnest and thickest wall, in mm.
    pub wall_mm: [f64; 2],
    /// The largest strippable undercut, in per cent (the part must stay below it).
    pub strip_pct: f64,
}

/// A checked value of the row in the unit the part check needs.
fn value<'a>(id: &str, row: &'a Row, key: &str, unit: &str) -> Result<&'a Value, String> {
    let v = row
        .values
        .get(key)
        .ok_or(format!("material '{id}': no {key} in materials.json"))?;
    if !v.checked || !v.is_known() {
        return Err(format!(
            "material '{id}': {key} is not from a checked source"
        ));
    }
    if v.unit.as_deref() != Some(unit) {
        return Err(format!("material '{id}': {key} is not in {unit}"));
    }
    Ok(v)
}

/// The part-check numbers of one plastic row.
pub fn from_row(id: &str, row: &Row) -> Result<Material, String> {
    let wall = value(id, row, "wall", "mm")?;
    let strip = value(id, row, "strip_undercut", "%")?;
    let (Some(lo), Some(hi)) = (wall.min, wall.max) else {
        return Err(format!("material '{id}': wall needs a min and a max"));
    };
    let strip_pct = strip
        .max
        .ok_or(format!("material '{id}': strip_undercut needs a max"))?;
    Ok(Material {
        name: row.name.clone(),
        wall_mm: [lo, hi],
        strip_pct,
    })
}

/// The ids of the materials that the part check takes.
pub fn ids(t: &Table) -> Vec<String> {
    t.rows
        .iter()
        .filter(|(_, r)| r.kind == KIND)
        .map(|(id, _)| id.clone())
        .collect()
}

/// The material with this id (case does not matter).
pub fn lookup(id: &str) -> Result<(String, Material), String> {
    let t = materials()?;
    let key = id.trim().to_ascii_lowercase();
    match t.rows.get(&key).filter(|r| r.kind == KIND) {
        Some(row) => Ok((key.clone(), from_row(&key, row)?)),
        None => Err(format!(
            "material '{id}': use one of {}",
            ids(&t).join(", ")
        )),
    }
}

/// Problems with the plastics of the table: a plastic without the numbers of the part check,
/// ranges that are not ranges, limits that are not per cents, a default that is not a plastic.
pub fn check_table(t: &Table) -> Vec<String> {
    let mut out = Vec::new();
    if !ids(t).iter().any(|id| id == DEFAULT) {
        out.push(format!("default '{DEFAULT}' is not a plastic"));
    }
    for id in ids(t) {
        let Some(row) = t.rows.get(&id) else { continue };
        match from_row(&id, row) {
            Err(e) => out.push(e),
            Ok(m) => {
                let [lo, hi] = m.wall_mm;
                if !(lo > 0.0 && hi > lo) {
                    out.push(format!("{id}: wall [{lo}, {hi}] is not a range above 0"));
                }
                if !(m.strip_pct > 0.0 && m.strip_pct < 100.0) {
                    out.push(format!(
                        "{id}: strip_undercut {} is not a per cent",
                        m.strip_pct
                    ));
                }
            }
        }
    }
    out
}
