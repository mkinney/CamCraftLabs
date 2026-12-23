//! Makes the tables of the translated texts (CamCraftLabs#1107). Provenance: our own code.

#[path = "../../build-support/keyed_locales.rs"]
mod locales;

use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let here = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    locales::write(&here.join("locales"), &out.join("locales.rs"))
}
