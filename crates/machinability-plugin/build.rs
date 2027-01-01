//! Makes the tables of the translated texts from locales/ (CamCraftLabs#1106), and the list of the
//! languages that a native speaker has reviewed (CamCraftLabs#1633).
//! Provenance: our own code.

#[path = "../../build-support/inputs.rs"]
mod inputs;
#[path = "../../build-support/locales.rs"]
mod locales;
#[path = "../../build-support/review.rs"]
mod review;
#[path = "../../build-support/review_table.rs"]
mod review_table;
#[path = "../../build-support/tables.rs"]
mod tables;

use std::path::PathBuf;

/// The catalogs whose texts the plugin shows: its own, and the machinability crate's findings and
/// cards. A language is reviewed when each of them says so (CamCraftLabs#1633).
const CATALOGS: [&str; 2] = ["locales", "../machinability/locales"];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let here = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    std::fs::write(
        out.join("locales.rs"),
        tables::tables(&locales::read(&here.join("locales"))?)?,
    )?;
    std::fs::write(
        out.join("reviewed.rs"),
        review_table::table(&CATALOGS.map(|dir| here.join(dir)))?,
    )?;
    Ok(())
}
