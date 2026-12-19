//! The checks of a plastic part that need nothing from each other: one file each in `checks/`,
//! which build.rs collects (CamCraftLabs#695). A new file there with a `run` function is a new
//! check, with no line in a shared list. Provenance: our own code.

use crate::bosses::Boss;
use crate::hit::Hit;
use crate::material::Material;
use crate::rules::Rules;
use crate::sample::Field;
use crate::settings::Settings;
use machinability::brep::Brep;
use machinability::geom::Mesh;

/// What a check can read.
pub struct Part<'a> {
    pub rules: &'a Rules,
    pub brep: &'a Brep,
    pub mesh: &'a Mesh,
    /// The wall measures.
    pub field: &'a Field,
    /// The nominal wall in mm; None when the part has no walls.
    pub nominal: Option<f64>,
    pub bosses: &'a [Boss],
    /// The settings, with the pull as a unit vector.
    pub settings: &'a Settings,
    /// Height of the parting plane along the pull, in mm.
    pub parting: f64,
    /// The id of the material and its row.
    pub material: (&'a str, &'a Material),
    /// The gate, weld-line and vent hints.
    pub hints: &'a [Hit],
}

type Check = fn(&Part) -> Result<Vec<Hit>, String>;

include!(concat!(env!("OUT_DIR"), "/checks.rs"));

/// The findings of every check of the folder, in the order of the file names.
pub fn run(part: &Part) -> Result<Vec<Hit>, String> {
    let mut hits = Vec::new();
    for check in ALL {
        hits.extend(check(part)?);
    }
    Ok(hits)
}
