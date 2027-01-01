//! Collects the rule files, the sketches and the checks (CamCraftLabs#695, docs/layout.md), and the
//! translated texts (CamCraftLabs#1106).
//! Provenance: our own code.

#[path = "../../build-support/collect.rs"]
mod collect;
#[path = "../../build-support/inputs.rs"]
mod inputs;
#[path = "../../build-support/locales.rs"]
mod locales;
#[path = "../../build-support/packed.rs"]
mod packed;

use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let here = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    let data = here.join("../../data/machinability");
    let mut text = String::new();
    collect::texts(&mut text, "RULES", &data.join("rules"), "json")?;
    collect::texts(&mut text, "SKETCHES", &data.join("pictures"), "svg")?;
    std::fs::write(out.join("collected.rs"), text)?;
    std::fs::write(
        out.join("checks.rs"),
        collect::checks(&here.join("src/checks"))?,
    )?;
    std::fs::write(
        out.join("locales.rs"),
        packed::tables(&locales::read(&here.join("locales"))?, &out)?,
    )?;
    Ok(())
}
