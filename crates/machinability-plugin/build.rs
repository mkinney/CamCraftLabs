//! Makes the tables of the translated texts from locales/ (CamCraftLabs#1106).
//! Provenance: our own code.

#[path = "../../build-support/locales.rs"]
mod locales;
#[path = "../../build-support/review.rs"]
mod review;
#[path = "../../build-support/tables.rs"]
mod tables;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let here = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    std::fs::write(
        out.join("locales.rs"),
        tables::tables(&locales::read(&here.join("locales"))?)?,
    )?;
    std::fs::write(out.join("reviewed.rs"), reviewed(&here)?)?;
    Ok(())
}

/// The `REVIEWED` table of the plugin (CamCraftLabs#1633): the languages that both this crate's
/// catalogs and the machinability crate's say that a native speaker reviewed them. The build
/// refuses a catalog whose `_note` holds no word on the review.
fn reviewed(here: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let own = review::folders(&here.join("locales"))?;
    let mach = review::folders(&here.join("../machinability/locales"))?;
    let both: Vec<&str> = own
        .iter()
        .map(String::as_str)
        .filter(|tag| mach.iter().any(|m| m == tag))
        .collect();
    let mut out = String::from(
        "/// The languages whose catalogs say that a native speaker reviewed them \
         (CamCraftLabs#1633): empty while no catalog says it. The Settings and the saved report \
         drop the machine-translation notice for these.\npub const REVIEWED: &[&str] = &[\n",
    );
    for tag in both {
        let _ = writeln!(out, "    {tag:?},");
    }
    out.push_str("];\n");
    Ok(out)
}
