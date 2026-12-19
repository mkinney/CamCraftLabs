//! The work material: its machinability rating, the score factor that follows from it, and the
//! limits that it makes stricter (CamCraftLabs#33, web research pass), and the handling note of a
//! material such as wood (CamCraftLabs#289).
//! Provenance: ratings from TMEH Vol. VI Table 11-1, Bralla, Design for Manufacturability Handbook,
//! Table 1.4.14, Machinery's Handbook 28th ed. and the other sources named in
//! data/machinability/materials.json; the factor is our own (rules.json weights).

use crate::rules::{Hit, HitSpec, Rules, hit};
use crate::settings::Settings;
use findings::Severity;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const MATERIALS_JSON: &str = include_str!("../../../data/machinability/materials.json");

/// The material when none is named.
pub const DEFAULT: &str = "aluminum-6061";

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Material {
    /// The name in the list, with the names shops buy it by ("Mild steel 1018 (cold-rolled / CRS)").
    pub name: String,
    /// ISO workpiece group (P, M, K, N, S), or `plastic`, `wood` or `composite`.
    #[serde(rename(serialize = "iso_group"))]
    pub group: String,
    /// Machinability in percent of AISI B1112 steel; none for plastics, wood and composites, and
    /// for a metal that no source rates by itself.
    pub rating: Option<f64>,
    pub rating_source: String,
    /// Full-width slot depth/width limit; None uses Settings::max_depth_ratio.
    #[serde(default)]
    pub slot_depth_ratio: Option<f64>,
    pub wall_factor: f64,
    pub hole_ratio_factor: f64,
    /// The coolant that the material wants, with its source (CamCraftLabs#290, MACH-COOLANT).
    pub coolant: crate::coolant::Need,
    /// Other names that a search finds (trade and shop names).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also: Vec<String>,
    /// What to take care of when cutting it (dust, grain, heat), shown as a note; no points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The sources of the note, in the form of `rating_source`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note_source: Option<String>,
    /// How much thread a steel screw needs in it (MACH-THREAD-ENGAGE, CamCraftLabs#635); none
    /// for plastics, wood and composites, which give no finding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread_engage: Option<crate::engage::Engage>,
    /// Sheet metals: the least inside bend radius by thickness, thinnest first (MACH-SHEET-BEND,
    /// CamCraftLabs#642). Empty: no value from a source, so the bends are not checked.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bend_k: Vec<BendK>,
    /// The source of `bend_k` with its page, and what the finding must say about it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bend_source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bend_note: Option<String>,
}

impl Material {
    /// Stainless steel (ISO M), titanium and nickel alloys (ISO S): they work-harden or are
    /// tough, so small drills and taps break more easily in them.
    pub fn is_tough(&self) -> bool {
        matches!(self.group.as_str(), "M" | "S")
    }
}

/// The least inside bend radius of a sheet, as a multiple of its thickness.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct BendK {
    /// The thickest sheet of this row in mm; none: the source gives no bound.
    pub up_to: Option<f64>,
    /// With the bend line across the rolling grain.
    pub across: f64,
    /// With the bend line along the grain; none: the source gives no number.
    pub along: Option<f64>,
}

/// A group of the list and its materials, from the easiest to the hardest to cut.
#[derive(Debug, Clone, Deserialize)]
pub struct ListGroup {
    pub group: String,
    pub ids: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Table {
    pub default: String,
    pub list: Vec<ListGroup>,
    pub materials: BTreeMap<String, Material>,
}

/// The whole table of materials.json.
pub fn table() -> Result<Table, String> {
    parse_table(MATERIALS_JSON)
}

/// A material table in the form of materials.json.
pub fn parse_table(json: &str) -> Result<Table, String> {
    serde_json::from_str(json).map_err(|e| format!("machinability materials.json: {e}"))
}

/// The ids of the materials, for a list of choices, in the order of the list (CamCraftLabs#289).
pub fn ids() -> Result<Vec<String>, String> {
    Ok(crate::material_list::list()?
        .into_iter()
        .map(|e| e.id)
        .collect())
}

/// The material with this id (case and spaces ignored).
pub fn lookup(id: &str) -> Result<(String, Material), String> {
    let key = id.trim().to_ascii_lowercase().replace([' ', '_'], "-");
    let t = table()?;
    match t.materials.get(&key) {
        Some(m) => Ok((key, m.clone())),
        None => Err(format!(
            "material '{id}': use one of {} (`machinability materials` lists them with their names)",
            ids()?.join(", ")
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

/// The finding that says why the score is lower, for a material that is harder to cut than
/// B1112 steel, or what to take care of, for a material with a note (wood: dust and grain). It
/// carries no points of its own; the factor does (analysis.rs), and a note changes no score.
pub fn check(rules: &Rules, id: &str, m: &Material, f: f64, at: crate::geom::V) -> Option<Hit> {
    let slow = m.rating.filter(|r| *r < 100.0);
    if slow.is_none() && m.note.is_none() {
        return None;
    }
    let mut extra = String::new();
    let (severity, what, measure) = match slow {
        Some(r) => {
            extra = format!(
                "{} is rated about {r:.0} % of free-cutting B1112 steel ({}); it is {}. The score is multiplied by {f:.2}.",
                m.name,
                m.rating_source,
                group_text(&m.group)
            );
            (
                if r < 50.0 {
                    Severity::Costly
                } else {
                    Severity::Note
                },
                format!("{} ({id}) is slower to cut than free-cutting steel", m.name),
                Some((
                    format!("rating {r:.0} % of B1112"),
                    "100 % or more for no reduction".into(),
                )),
            )
        }
        None => (
            Severity::Note,
            format!("{} ({id}) needs care when it is cut", m.name),
            None,
        ),
    };
    if let Some(n) = &m.note {
        if !extra.is_empty() {
            extra.push(' ');
        }
        extra.push_str(n);
        if let Some(s) = &m.note_source {
            extra.push_str(&format!(" ({s})"));
        }
        if slow.is_none() {
            extra.push_str(" The score does not change for it.");
        }
    }
    if m.wall_factor > 1.0 {
        extra.push_str(&format!(
            " The thinnest wall for this material is {} times the default.",
            crate::machines::short(m.wall_factor)
        ));
    }
    Some(hit(
        rules,
        HitSpec {
            rule: "MACH-MATERIAL",
            severity: Some(severity),
            what,
            detail: "whole part (the work material)".into(),
            measure,
            extra,
            faces: Vec::new(),
            at,
        },
    ))
}

fn group_text(group: &str) -> &'static str {
    match group {
        "P" => "steel (ISO P)",
        "M" => {
            "stainless steel (ISO M): it work-hardens, so the tool must keep cutting under the hardened skin"
        }
        "K" => "cast iron (ISO K): short chips and abrasive dust",
        "S" => {
            "titanium or heat-resistant alloy (ISO S): heat stays at the cutting edge, and the cutting speed is low"
        }
        "N" => "a non-ferrous metal (ISO N)",
        _ => "metal",
    }
}
