//! Collects the rule files, the sources, the open questions, the sketches and the checks
//! (CamCraftLabs#695, docs/layout.md). Provenance: our own code.

mod build_catalog;
#[path = "../../build-support/collect.rs"]
mod collect;
#[path = "../../build-support/inputs.rs"]
mod inputs;
#[path = "../../build-support/keyed_locales.rs"]
mod locales;
#[path = "../../build-support/packed.rs"]
mod packed;

use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let here = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    let data = here.join("../../data/mold");
    let mut text = String::new();
    for (name, folder, ext) in [
        ("RULES", "rules", "json"),
        ("MACHINES", "machines", "json"),
        ("SOURCES", "sources", "json"),
        ("OPEN_QUESTIONS", "open_questions", "json"),
        ("SKETCHES", "pictures", "svg"),
    ] {
        collect::texts(&mut text, name, &data.join(folder), ext)?;
    }
    std::fs::write(out.join("collected.rs"), text)?;
    std::fs::write(
        out.join("checks.rs"),
        collect::checks(&here.join("src/checks"))?,
    )?;
    build_catalog::write(&here, &out)?;
    let (names, languages) = locales::read(&here.join("locales"))?;
    let tables = packed::tables(&languages, &out)?;
    std::fs::write(out.join("locales.rs"), names + &tables)?;
    Ok(())
}
