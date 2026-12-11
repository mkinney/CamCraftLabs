//! The work material: its machinability rating, the score factor that follows from it, and the
//! limits that it makes stricter (CamCraftLabs#33, web research pass).
//! Provenance: ratings from Bralla, Design for Manufacturability Handbook, Table 1.4.14, and the
//! web sources named in data/machinability/materials.json; the factor is our own (rules.json weights).

use crate::rules::{Hit, HitSpec, Rules, hit};
use crate::settings::Settings;
use findings::Severity;
use serde::Deserialize;
use std::collections::BTreeMap;

const MATERIALS_JSON: &str = include_str!("../../../data/machinability/materials.json");

/// The material when none is named.
pub const DEFAULT: &str = "aluminum-6061";

#[derive(Debug, Clone, Deserialize)]
pub struct Material {
    pub name: String,
    /// ISO workpiece group (P, M, N, S) or `plastic`.
    pub group: String,
    /// Machinability in percent of AISI B1112 steel; none for plastics.
    pub rating: Option<f64>,
    pub rating_source: String,
    pub wall_factor: f64,
    pub hole_ratio_factor: f64,
    /// The coolant that the material wants, with its source (CamCraftLabs#290, MACH-COOLANT).
    pub coolant: crate::coolant::Need,
}

#[derive(Debug, Deserialize)]
struct Table {
    materials: BTreeMap<String, Material>,
}

fn table() -> Result<Table, String> {
    serde_json::from_str(MATERIALS_JSON).map_err(|e| format!("machinability materials.json: {e}"))
}

/// The ids of the materials, for a list of choices.
pub fn ids() -> Result<Vec<String>, String> {
    Ok(table()?.materials.into_keys().collect())
}

/// The material with this id (case and spaces ignored).
pub fn lookup(id: &str) -> Result<(String, Material), String> {
    let key = id.trim().to_ascii_lowercase().replace([' ', '_'], "-");
    let t = table()?;
    match t.materials.get(&key) {
        Some(m) => Ok((key, m.clone())),
        None => Err(format!(
            "material '{id}': use one of {}",
            t.materials.keys().cloned().collect::<Vec<_>>().join(", ")
        )),
    }
}

/// Score factor: 1 for a rating of 100 (B1112) or more, falling in a straight line to `floor`
/// at a rating of 0. A material without a rating (plastics) has factor 1.
pub fn factor(m: &Material, floor: f64) -> f64 {
    match m.rating {
        Some(r) => floor + (1.0 - floor) * (r / 100.0).clamp(0.0, 1.0),
        None => 1.0,
    }
}

/// The settings with the limits of this material: a thicker least wall and a shallower hole.
pub fn apply(s: &Settings, m: &Material) -> Settings {
    let mut out = s.clone();
    // rounded to 0.01 so that 3 x 0.6667 reads as 2, not 2.0000999
    out.min_wall = (out.min_wall * m.wall_factor * 100.0).round() / 100.0;
    out.max_hole_ratio = (out.max_hole_ratio * m.hole_ratio_factor * 100.0).round() / 100.0;
    out
}

/// The finding that says why the score is lower: only for a material that is harder to cut
/// than B1112 steel. It carries no points of its own; the factor does (analysis.rs).
pub fn check(rules: &Rules, id: &str, m: &Material, f: f64, at: crate::geom::V) -> Option<Hit> {
    let r = m.rating.filter(|r| *r < 100.0)?;
    let severity = if r < 50.0 {
        Severity::Costly
    } else {
        Severity::Note
    };
    let group = match m.group.as_str() {
        "P" => "steel (ISO P)",
        "M" => {
            "stainless steel (ISO M): it work-hardens, so the tool must keep cutting under the hardened skin"
        }
        "S" => {
            "titanium or heat-resistant alloy (ISO S): heat stays at the cutting edge, and the cutting speed is low"
        }
        _ => "metal",
    };
    let mut extra = format!(
        "{} is rated about {r:.0} % of free-cutting B1112 steel ({}); it is {group}. The score is multiplied by {f:.2}.",
        m.name, m.rating_source
    );
    if m.wall_factor > 1.0 {
        extra.push_str(&format!(
            " The thinnest wall for this material is {:.1} times the default.",
            m.wall_factor
        ));
    }
    Some(hit(
        rules,
        HitSpec {
            rule: "MACH-MATERIAL",
            severity: Some(severity),
            what: format!("{} ({id}) is slower to cut than free-cutting steel", m.name),
            detail: "whole part (the work material)".into(),
            measure: Some((
                format!("rating {r:.0} % of B1112"),
                "100 % or more for no reduction".into(),
            )),
            extra,
            faces: Vec::new(),
            at,
        },
    ))
}
