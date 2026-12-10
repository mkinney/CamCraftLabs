//! mold (CamCraftLabs#232): checks a part for injection molding along a pull direction with a
//! flat parting plane: draft, undercuts, walls, corners, ribs and bosses, as findings in the
//! shared form of the `findings` crate. The part is read like `machinability` reads it (STEP
//! through the reader container, a SolidCraft design through SolidCraft headless).
//! Provenance: our own code; rule sources are named in data/mold/rules.json, from
//! docs/decisions/226-mold-research.md.

pub mod bosses;
pub mod check;
pub mod corners;
pub mod draft;
pub mod material;
pub mod mcp;
pub mod ribs;
pub mod rules;
pub mod sample;
pub mod settings;
pub mod topo;
pub mod undercut;
pub mod walls;

pub use check::{Check, check};
pub use settings::Settings;

/// Reads a part (STEP, SolidCraft design or reader JSON) and checks it.
pub fn check_file(path: &str, s: &Settings) -> Result<Check, String> {
    let b = machinability::reader::load(path)?;
    check(path, &b, s)
}
