//! Collects independent postcheck rule fragments; own format, following CamCraftLabs#695.

#[allow(dead_code)] // The shared collector also serves crates with Rust check modules.
#[path = "../../build-support/collect.rs"]
mod collect;
#[path = "../../build-support/inputs.rs"]
mod inputs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let here = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR")?);
    let mut text = String::new();
    collect::texts(
        &mut text,
        "RULE_FRAGMENTS",
        &here.join("bindings/rules"),
        "json",
    )?;
    std::fs::write(out.join("rules.rs"), text)?;
    Ok(())
}
