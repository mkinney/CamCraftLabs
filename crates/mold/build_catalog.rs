//! Collect independent English catalog fragments. Provenance: our own standard-library code.
use std::error::Error;
use std::fmt::Write as _;
use std::path::Path;

pub fn write(here: &Path, out: &Path) -> Result<(), Box<dyn Error>> {
    let dir = here.join("src/catalog/en");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut paths = std::fs::read_dir(&dir)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()?;
    paths.sort();
    let mut text = String::new();
    let mut parts = Vec::new();
    for (i, path) in paths.iter().enumerate() {
        if !path.is_file() || path.extension().and_then(|s| s.to_str()) != Some("rs") {
            return Err(format!("{}: expected a Rust catalog fragment", path.display()).into());
        }
        writeln!(text, "#[path = {:?}] mod collected_{i};", path)?;
        parts.push(format!("collected_{i}::ENTRIES"));
    }
    parts.push("S_TO_W".to_string());
    writeln!(text, "const PARTS: &[Entries] = &[{}];", parts.join(", "))?;
    std::fs::write(out.join("catalog_parts.rs"), text)?;
    Ok(())
}
