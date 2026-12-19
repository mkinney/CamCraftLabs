//! The checks that need nothing from each other: one file each in `checks/`, which build.rs
//! collects (CamCraftLabs#695). A new file there with a `run` function is a new check, with no
//! line in a shared list. Provenance: our own code.

use crate::access::Access;
use crate::brep::Brep;
use crate::geom::Mesh;
use crate::material::Material;
use crate::rules::{Hit, Rules};
use crate::settings::Settings;

/// What a check can read.
pub struct Part<'a> {
    pub rules: &'a Rules,
    pub brep: &'a Brep,
    pub mesh: &'a Mesh,
    pub access: &'a Access,
    /// The chosen setups, as indices of the settings' directions.
    pub setups: &'a [usize],
    pub settings: &'a Settings,
    /// The id of the material and its row.
    pub material: (&'a str, &'a Material),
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
