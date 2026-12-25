//! MOLD-WALL-VAR alone on one part, with the inputs that `mold::check` gives it. The samples are
//! made once for all materials, so a test of many parts takes a fraction of the time of full checks.
//! Provenance: our own test helper (CamCraftLabs#1063).

use machinability::brep::Brep;
use machinability::geom::Mesh;
use mold::Settings;
use mold::sample::Field;

pub struct OneRule<'a> {
    part: &'a Brep,
    mesh: Mesh,
    field: Field,
    spacing: f64,
}

impl<'a> OneRule<'a> {
    pub fn new(part: &'a Brep, spacing: f64) -> Self {
        let mesh = Mesh::from_brep(part);
        let field = Field::compute(&mesh, spacing);
        OneRule {
            part,
            mesh,
            field,
            spacing,
        }
    }

    /// The measured texts of the findings, as `support/plate.rs` gives them from a full check.
    pub fn measured(&self, material: &str) -> Vec<String> {
        let rules = mold::rules::rules().expect("rules");
        let (id, mat) = mold::material::lookup(material).expect("material");
        let settings = Settings {
            material: material.into(),
            spacing: self.spacing,
            ..Settings::default()
        };
        let bosses = mold::bosses::find(self.part);
        let part = mold::wall_var::Part {
            brep: self.part,
            field: &self.field,
            nominal: self.field.nominal().expect("a nominal wall"),
            bosses: &bosses,
            mesh: &self.mesh,
            settings: &settings,
            needs: mold::draft::Needs::of(&rules, &settings, &mat).expect("needs"),
        };
        let hits = mold::wall_var::check(&rules, &part, (&id, &mat), &[], &[]).expect("check");
        hits.into_iter()
            .map(|h| h.finding.why.measured.unwrap_or_default())
            .collect()
    }
}
