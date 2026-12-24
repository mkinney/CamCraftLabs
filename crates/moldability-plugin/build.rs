//! Turns the texts of `locales/` into static tables when the crate is compiled (CamCraftLabs#1107):
//! the plugin runs on a counted budget, the `design.changed` listener on half of a fixed fuel
//! (CamCraftLabs#566) and `describe` on a fixed fuel (CamCraftLabs#384), so it reads no JSON while
//! it runs. Provenance: our own code.

#[path = "../../build-support/keyed_locales.rs"]
mod locales;

use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let here = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    locales::write(&here.join("locales"), &out.join("locales.rs"))
}
