//! Puts the wire EDM machine files (`machines/wire-edm/*.toml`) into the binary, so that
//! `nc-lint lint --machine <id>` needs no files beside it, and a new machine is one new file and
//! no line in a list (CamCraftLabs#1086, docs/layout.md). Provenance: our own code.

use std::error::Error;
use std::fmt::Write as _;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    let dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?).join("../../machines/wire-edm");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files = Vec::new();
    for entry in std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry?.path();
        if path.extension().and_then(|e| e.to_str()) == Some("toml") {
            let stem = path.file_stem().and_then(|s| s.to_str());
            let id = stem.ok_or_else(|| format!("{}: not UTF-8", path.display()))?;
            files.push((id.to_string(), path.display().to_string()));
        }
    }
    if files.is_empty() {
        return Err(format!("{}: no .toml file", dir.display()).into());
    }
    files.sort();
    let mut out = String::from("pub(super) const FILES: &[(&str, &str)] = &[\n");
    for (id, path) in files {
        writeln!(out, "    ({id:?}, include_str!({path:?})),")?;
    }
    out.push_str("];\n");
    std::fs::write(
        PathBuf::from(std::env::var("OUT_DIR")?).join("wire_machines.rs"),
        out,
    )?;
    Ok(())
}
