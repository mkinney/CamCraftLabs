//! mold: the mold design data of the mold research (CamCraftLabs#231: the rule table, processes,
//! materials and machines, each value with its source and printed page) and the part check
//! (CamCraftLabs#232): a part along a pull direction with a flat parting plane, checked for
//! draft, undercuts, walls, corners, ribs and bosses, as findings in the shared form of the
//! `findings` crate. The part is read like `machinability` reads it (STEP through the reader
//! container, a SolidCraft design through SolidCraft headless).
//! Provenance: our own code and rule texts; the numbers and their sources are named in
//! data/mold/, from docs/decisions/226-mold-research.md. The shot, clamp and machine fit
//! (CamCraftLabs#233) is in `fit`.

pub mod bosses;
pub mod check;
pub mod corners;
pub mod data;
pub mod draft;
pub mod fit;
mod fit_checks;
pub mod hit;
pub mod material;
pub mod mcp;
pub mod mesh;
pub mod ribs;
pub mod rules;
pub mod sample;
pub mod settings;
pub mod topo;
pub mod undercut;
pub mod walls;

pub use check::{Check, check};
pub use settings::Settings;

/// The shipped rule table, `data/mold/rules.json`.
pub const RULES_JSON: &str = include_str!("../../../data/mold/rules.json");
/// The shipped process table, `data/mold/processes.json`.
pub const PROCESSES_JSON: &str = include_str!("../../../data/mold/processes.json");
/// The shipped material table, `data/mold/materials.json`.
pub const MATERIALS_JSON: &str = include_str!("../../../data/mold/materials.json");
/// The shipped machine table, `data/mold/machines.json`.
pub const MACHINES_JSON: &str = include_str!("../../../data/mold/machines.json");

/// Reads a part (STEP, SolidCraft design or reader JSON) and checks it.
pub fn check_file(path: &str, s: &Settings) -> Result<Check, String> {
    let b = machinability::reader::load(path)?;
    check(path, &b, s)
}
