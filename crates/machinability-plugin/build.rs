//! Makes the tables of the translated texts from locales/ (CamCraftLabs#1106).
//! Provenance: our own code.

#[path = "../../build-support/locales.rs"]
mod locales;

use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let here = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    std::fs::write(
        out.join("locales.rs"),
        locales::tables(&here.join("locales"))?,
    )?;
    Ok(())
}
