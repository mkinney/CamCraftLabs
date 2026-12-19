//! Provenance: resin rib/boss limits from Bayer Part and Mold Design, pp. 25 and 28;
//! face mapping and the 1 mm exemption are our interpretation for CamCraftLabs#648.
use crate::{material::Material, rules::Rules, sample::Field, settings::Settings};

pub struct Limits<'a> {
    pub material: &'a Material,
    pub settings: &'a Settings,
    pub field: &'a Field,
}

impl Limits<'_> {
    /// Cosmetic status follows the supporting wall and its opposite ray-hit faces. Texture
    /// hides sink only on the particular show face carrying it, not on unrelated faces.
    pub fn ratio(&self, bases: &[usize], fallback: f64, rules: &Rules) -> (f64, String) {
        let cosmetic = bases.iter().any(|&base| {
            std::iter::once(base)
                .chain(
                    self.field
                        .of_face(base)
                        .into_iter()
                        .filter_map(|i| self.field.ray[i].map(|(_, f)| f)),
                )
                .any(|f| self.settings.cosmetic_faces.contains(&f) && !self.settings.textured(f))
        });
        let cited = if cosmetic {
            &self.material.rib_minimal
        } else {
            &self.material.rib_slight
        };
        match cited {
            Some(v) => (
                v.value.unwrap_or(fallback),
                format!(
                    "{}: {} face limit, {}. The thin-wall exemption applies at nominal walls of 1 mm or less; between 1 and 1.5 mm this is conservative.",
                    self.material.name,
                    if cosmetic {
                        "untextured cosmetic"
                    } else {
                        "hidden or textured"
                    },
                    v.cite(rules)
                ),
            ),
            None => (
                fallback,
                format!(
                    "{} has no resin-specific rib table value; using the existing {fallback} x wall fallback (including PP and PE).",
                    self.material.name
                ),
            ),
        }
    }
}
