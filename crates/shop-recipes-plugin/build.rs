//! Collects the recipes: each folder of `src/things` is one (its `mod.rs`, `en.json` and
//! `sources.json`), so a new recipe adds a folder and no line to a shared list (docs/layout.md).
//! Provenance: our own code; standard library only.

use std::error::Error;
use std::fmt::Write as _;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    let dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?).join("src/things");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut names = Vec::new();
    for entry in std::fs::read_dir(&dir)? {
        let path = entry?.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() && !name.starts_with('.') {
            for file in ["mod.rs", "en.json", "sources.json"] {
                if !path.join(file).is_file() {
                    return Err(format!("{}: no {file}", path.display()).into());
                }
            }
            names.push(name.to_string());
        }
    }
    names.sort();
    let mut out = String::new();
    for name in &names {
        let path = dir.join(name).join("mod.rs").display().to_string();
        writeln!(out, "#[path = {path:?}]\npub mod {name};")?;
    }
    let list = |what: &str| {
        let items: Vec<String> = names.iter().map(|n| format!("{n}::{what}")).collect();
        items.join(", ")
    };
    writeln!(out, "/// Every recipe, by the name of its folder.")?;
    writeln!(out, "pub const ALL: &[Thing] = &[{}];", list("THING"))?;
    let target = PathBuf::from(std::env::var("OUT_DIR")?).join("things.rs");
    std::fs::write(target, out)?;
    Ok(())
}
