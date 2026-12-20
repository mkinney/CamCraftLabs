//! Provenance: resin rib/boss limits from Bayer Part and Mold Design, pp. 25 and 28;
//! face mapping and the 1 mm exemption are our interpretation for CamCraftLabs#648.
use crate::{catalog::tr, material::Material, rules::Rules, sample::Field, settings::Settings};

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
                tr!(
                    if cosmetic {
                        "rib.resin.cosmetic"
                    } else {
                        "rib.resin.hidden"
                    },
                    material = self.material.name,
                    source = v.cite(rules)
                ),
            ),
            None => (
                fallback,
                tr!(
                    "rib.resin.none",
                    material = self.material.name,
                    ratio = fallback
                ),
            ),
        }
    }
}
