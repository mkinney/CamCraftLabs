//! Mold design data: the rule table, processes, materials and machines of the mold research
//! (docs/decisions/226-mold-research.md), each value with its source and printed page.
//! Provenance: our own code and rule texts; the numbers and their sources are named in data/mold/.

pub mod data;
pub mod fit;
mod fit_checks;
pub mod mesh;
pub mod rules;

/// The shipped rule table, `data/mold/rules.json`.
pub const RULES_JSON: &str = include_str!("../../../data/mold/rules.json");
/// The shipped process table, `data/mold/processes.json`.
pub const PROCESSES_JSON: &str = include_str!("../../../data/mold/processes.json");
/// The shipped material table, `data/mold/materials.json`.
pub const MATERIALS_JSON: &str = include_str!("../../../data/mold/materials.json");
/// The shipped machine table, `data/mold/machines.json`.
pub const MACHINES_JSON: &str = include_str!("../../../data/mold/machines.json");
