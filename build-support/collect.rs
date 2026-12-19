//! Shared by the build scripts of `machinability` and `mold`: collects the files of a folder into
//! a table, so that a new rule adds files and no line to a shared list (CamCraftLabs#695).
//! Provenance: our own code; standard library only.

use std::error::Error;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The files of `dir` with the extension `ext`, by file stem in order. A file with another
/// extension is an error, so that a misspelled name is not left out in silence.
fn files(dir: &Path, ext: &str) -> Result<Vec<(String, PathBuf)>, Box<dyn Error>> {
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry?.path();
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        if stem.starts_with('.') {
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some(ext) {
            return Err(format!("{}: not a .{ext} file", path.display()).into());
        }
        out.push((stem.to_string(), path));
    }
    if out.is_empty() {
        return Err(format!("{}: no .{ext} file", dir.display()).into());
    }
    out.sort();
    Ok(out)
}

/// `pub const NAME: &[(&str, &str)]`: the stem and the text of each file of `dir`.
pub fn texts(out: &mut String, name: &str, dir: &Path, ext: &str) -> Result<(), Box<dyn Error>> {
    writeln!(out, "pub const {name}: &[(&str, &str)] = &[")?;
    for (stem, path) in files(dir, ext)? {
        writeln!(
            out,
            "    ({stem:?}, include_str!({:?})),",
            path.display().to_string()
        )?;
    }
    writeln!(out, "];")?;
    Ok(())
}

/// A `pub mod` for each Rust file of `dir`, and the list `ALL` of their `run` functions.
pub fn checks(dir: &Path) -> Result<String, Box<dyn Error>> {
    let found = files(dir, "rs")?;
    let mut out = String::new();
    for (stem, path) in &found {
        writeln!(out, "#[path = {:?}]", path.display().to_string())?;
        writeln!(out, "pub mod {stem};")?;
    }
    let list: Vec<String> = found.iter().map(|(s, _)| format!("{s}::run")).collect();
    writeln!(out, "const ALL: &[Check] = &[{}];", list.join(", "))?;
    Ok(out)
}
