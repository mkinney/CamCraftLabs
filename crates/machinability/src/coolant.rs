//! The machine's coolant (flood, mist, air blast only, none) and MACH-COOLANT: the work material
//! wants more coolant than the machine has (CamCraftLabs#290). The features that suffer first are
//! the deep holes and pockets, where the chips must be carried out.
//! Provenance: the need of each material and its source are in data/machinability/materials.json;
//! the depth limits (holes deeper than 3 x D, pockets deeper than 2 x the tool diameter) are
//! those of CamCraftLabs#290; the feature finder is our own (cyl.rs, walls.rs).

use crate::access::Access;
use crate::brep::Brep;
use crate::geom::{Mesh, V};
use crate::material::Material;
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::Settings;
use findings::Severity;
use serde::{Deserialize, Serialize};

/// The coolant that a machine delivers, or that a material wants, from least to most.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum Coolant {
    /// No coolant: cut dry.
    #[serde(rename = "none", alias = "dry")]
    Dry,
    /// Air blast only: blows the chips away, cools a little.
    #[serde(alias = "air-blast")]
    Air,
    /// Mist (or minimum-quantity lubrication).
    Mist,
    /// Flood coolant. The default.
    #[default]
    Flood,
}

/// All choices, most first (the order of the page's list).
pub const ALL: [Coolant; 4] = [Coolant::Flood, Coolant::Mist, Coolant::Air, Coolant::Dry];

impl Coolant {
    /// The id of the CLI, the MCP input and the page: `flood`, `mist`, `air`, `none`.
    pub fn id(self) -> &'static str {
        match self {
            Coolant::Flood => "flood",
            Coolant::Mist => "mist",
            Coolant::Air => "air",
            Coolant::Dry => "none",
        }
    }

    /// The name for people: `Flood`, `Mist`, `Air blast only`, `None (dry)`.
    pub fn label(self) -> &'static str {
        match self {
            Coolant::Flood => "Flood",
            Coolant::Mist => "Mist",
            Coolant::Air => "Air blast only",
            Coolant::Dry => "None (dry)",
        }
    }
}

/// Reads `flood`, `mist`, `air` (also `air-blast`) or `none` (also `dry`), case ignored.
pub fn parse(text: &str) -> Result<Coolant, String> {
    let t = text.trim().to_ascii_lowercase().replace([' ', '_'], "-");
    match t.as_str() {
        "flood" => Ok(Coolant::Flood),
        "mist" | "mql" => Ok(Coolant::Mist),
        "air" | "air-blast" | "air-blast-only" => Ok(Coolant::Air),
        "none" | "dry" | "no" => Ok(Coolant::Dry),
        _ => Err(format!("coolant '{text}': use flood, mist, air or none")),
    }
}

/// What a work material wants (materials.json, `coolant`); also in the material list's JSON.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Need {
    /// The least coolant that the material wants.
    pub need: Coolant,
    /// True where the source says that less coolant only shortens the tool life: the finding is
    /// then a note, not costly.
    #[serde(default)]
    pub tool_life_only: bool,
    /// What goes wrong with less, in our own words.
    pub why: String,
    /// The book and printed page, or the web page, that says it.
    pub source: String,
}

/// A hole is deep for chips past this depth to diameter ratio (CamCraftLabs#290).
pub const DEEP_HOLE_RATIO: f64 = 3.0;
/// A pocket is deep for chips past this depth to tool diameter ratio (CamCraftLabs#290).
pub const DEEP_POCKET_RATIO: f64 = 2.0;
/// At most this many features are named in the finding; the rest are counted.
const LISTED: usize = 6;

/// One deep hole or pocket that needs the coolant most.
#[derive(Debug, Clone, PartialEq)]
pub struct Feature {
    pub text: String,
    pub faces: Vec<usize>,
}

/// The holes deeper than 3 x D and the pockets deeper than 2 x the tool diameter: the holes
/// first, then the pockets, each by depth, deepest first.
pub fn deep_features(brep: &Brep, mesh: &Mesh, acc: &Access, s: &Settings) -> Vec<Feature> {
    let mut holes: Vec<(f64, Feature)> = crate::cyl::groups(brep)
        .into_iter()
        .filter(|g| g.is_hole() && g.depth > DEEP_HOLE_RATIO * 2.0 * g.radius)
        .map(|g| {
            let d = 2.0 * g.radius;
            let text = format!(
                "hole D{d:.2}, {:.1} mm deep ({:.1} x D) at {}",
                g.depth,
                g.depth / d,
                p3(g.centre)
            );
            (
                g.depth,
                Feature {
                    text,
                    faces: g.faces,
                },
            )
        })
        .collect();
    let tool = 2.0 * s.tool_min_radius;
    let mut pockets: Vec<(f64, Feature)> = crate::walls::pocket_floors(brep, mesh, acc, s)
        .into_iter()
        .filter(|f| f.depth > DEEP_POCKET_RATIO * tool)
        .map(|f| {
            let text = format!(
                "pocket floor face {}, {:.1} mm deep ({:.1} x the {tool:.1} mm tool) near {}",
                f.face,
                f.depth,
                f.depth / tool,
                p3(f.at)
            );
            let mut faces = vec![f.face];
            faces.extend(f.walls.iter().filter(|w| **w != f.face));
            faces.dedup();
            (f.depth, Feature { text, faces })
        })
        .collect();
    holes.sort_by(|a, b| b.0.total_cmp(&a.0));
    pockets.sort_by(|a, b| b.0.total_cmp(&a.0));
    holes.into_iter().chain(pockets).map(|(_, f)| f).collect()
}

/// The list of features for the finding: at most `LISTED`, then how many more.
fn feature_list(list: &[Feature]) -> String {
    let mut parts: Vec<String> = list.iter().take(LISTED).map(|f| f.text.clone()).collect();
    if list.len() > LISTED {
        parts.push(format!("and {} more", list.len() - LISTED));
    }
    parts.join("; ")
}

/// The finding, when the material wants more coolant than the machine has.
pub fn check(
    rules: &Rules,
    id: &str,
    m: &Material,
    have: Coolant,
    features: &[Feature],
    at: V,
) -> Option<Hit> {
    let need = &m.coolant;
    if have >= need.need {
        return None;
    }
    let severity = if need.tool_life_only {
        Severity::Note
    } else {
        Severity::Costly
    };
    let suffers = if features.is_empty() {
        format!(
            "The part has no hole deeper than {DEEP_HOLE_RATIO} x D and no pocket deeper than {DEEP_POCKET_RATIO} x the tool diameter, so the whole part pays in tool life and finish."
        )
    } else {
        format!(
            "Deep holes and pockets suffer first, because the chips must be carried out of them: {}.",
            feature_list(features)
        )
    };
    let extra = format!(
        "{} wants {} ({}); the machine has {}. {} Source for this material: {}. {suffers}",
        m.name,
        need.need.label().to_lowercase(),
        need.why,
        have.label().to_lowercase(),
        if need.tool_life_only {
            "The source says that less coolant mainly shortens the tool life."
        } else {
            "With less, the cut runs hot and the chips stay in the cut."
        },
        need.source
    );
    let detail = if features.is_empty() {
        "whole part (the work material and the machine's coolant)".to_string()
    } else {
        format!(
            "whole part; {} deep feature{}",
            features.len(),
            if features.len() == 1 { "" } else { "s" }
        )
    };
    Some(hit(
        rules,
        HitSpec {
            rule: "MACH-COOLANT",
            severity: Some(severity),
            what: format!(
                "{} ({id}) wants {}, the machine has {}",
                m.name,
                need.need.label().to_lowercase(),
                have.label().to_lowercase()
            ),
            detail,
            measure: Some((
                format!("machine coolant: {}", have.id()),
                format!("{} or more", need.need.id()),
            )),
            extra,
            faces: features.iter().flat_map(|f| f.faces.clone()).collect(),
            at,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_choices_read_and_order() {
        assert_eq!(parse("Flood"), Ok(Coolant::Flood));
        assert_eq!(parse(" mist "), Ok(Coolant::Mist));
        assert_eq!(parse("air blast"), Ok(Coolant::Air));
        assert_eq!(parse("dry"), Ok(Coolant::Dry));
        assert_eq!(parse("none"), Ok(Coolant::Dry));
        assert!(parse("oil").is_err_and(|e| e.contains("flood, mist, air or none")));
        assert!(Coolant::Dry < Coolant::Air && Coolant::Air < Coolant::Mist);
        assert!(Coolant::Mist < Coolant::Flood);
        assert_eq!(Coolant::default(), Coolant::Flood);
        for c in ALL {
            assert_eq!(parse(c.id()), Ok(c));
        }
    }

    #[test]
    fn the_ids_are_the_json_names() {
        for c in ALL {
            let j = serde_json::to_string(&c).expect("json");
            assert_eq!(j, format!("\"{}\"", c.id()));
            let back: Coolant = serde_json::from_str(&j).expect("back");
            assert_eq!(back, c);
        }
        let dry: Coolant = serde_json::from_str("\"dry\"").expect("dry");
        assert_eq!(dry, Coolant::Dry);
    }

    #[test]
    fn a_long_list_is_cut_and_counted() {
        let list: Vec<Feature> = (0..8)
            .map(|i| Feature {
                text: format!("f{i}"),
                faces: vec![i],
            })
            .collect();
        assert_eq!(feature_list(&list), "f0; f1; f2; f3; f4; f5; and 2 more");
        assert_eq!(feature_list(&list[..2]), "f0; f1");
    }
}
