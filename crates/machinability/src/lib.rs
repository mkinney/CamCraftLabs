//! machinability (CamCraftLabs#33): rates how easy a part is to mill on a 3-axis mill.
//! Reads a STEP file through an OpenCascade container, checks the B-rep and its mesh with
//! our own ray casting, and reports findings in the shared form of the `findings` crate.
//! Provenance: our own code; rule sources are named in data/machinability/rules.json.

pub mod access;
pub mod analysis;
pub mod brep;
pub mod corners;
pub mod cyl;
pub mod geom;
pub mod holes;
pub mod mcp;
pub mod reader;
pub mod rules;
pub mod settings;
pub mod stock;
pub mod walls;

pub use analysis::{Analysis, analyze};
pub use settings::Settings;

/// Reads a part (STEP or reader JSON) and analyzes it.
pub fn analyze_file(path: &str, s: &Settings) -> Result<Analysis, String> {
    let b = reader::load(path)?;
    analyze(path, &b, s)
}

#[cfg(test)]
mod tests;
