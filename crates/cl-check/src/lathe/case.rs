//! A lathe case as TOML data: the posted program, the part profile (inline
//! meridian or a revolved OBJ), the tools and one entry for each operation.
//! A path is relative to the folder of the case file; a path that begins with
//! `camcraft:` is relative to the CamCraft checkout given by the caller (the
//! catalog files are read from there and never copied here). Source: our own
//! design.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::check::{self, OpSpec, Output, Tolerances, ToolSpec};
use super::nc;
use super::profile::Profile;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub name: String,
    /// The posted NC program.
    pub nc: String,
    /// The meridian of the part, as (r, z) points (own data) ...
    pub profile: Option<Vec<[f64; 2]>>,
    /// ... or a revolved OBJ mesh of the part.
    pub part_obj: Option<String>,
    /// X words are diameters (the default, as on the catalog lathe post).
    #[serde(default = "yes")]
    pub diameter: bool,
    #[serde(default)]
    pub tolerance: Tolerances,
    #[serde(default)]
    pub tool: Vec<ToolSpec>,
    #[serde(default)]
    pub op: Vec<OpSpec>,
}

fn yes() -> bool {
    true
}

impl Case {
    pub fn parse(text: &str) -> Result<Case, String> {
        toml::from_str(text).map_err(|e| format!("case: {e}"))
    }
}

fn resolve(dir: &Path, camcraft: Option<&Path>, p: &str) -> Result<PathBuf, String> {
    match p.strip_prefix("camcraft:") {
        Some(rest) => camcraft.map(|c| c.join(rest)).ok_or_else(|| {
            format!("{p}: a camcraft: path needs the CamCraft checkout (--camcraft)")
        }),
        None => Ok(dir.join(p)),
    }
}

fn read(p: &Path) -> Result<String, String> {
    std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
}

/// The part profile of the case.
pub fn profile(case: &Case, dir: &Path, camcraft: Option<&Path>) -> Result<Profile, String> {
    match (&case.profile, &case.part_obj) {
        (Some(p), None) => Profile::new(p.clone()),
        (None, Some(f)) => Profile::from_revolved_obj(&read(&resolve(dir, camcraft, f)?)?),
        _ => Err("case needs exactly one of profile and part_obj".into()),
    }
}

/// Runs `case` on the program text `nc_text`.
pub fn run_with(
    case: &Case,
    dir: &Path,
    camcraft: Option<&Path>,
    nc_text: &str,
) -> Result<Output, String> {
    let ops = nc::read(nc_text, case.diameter)?;
    check_ops(case, dir, camcraft, &ops)
}

fn check_ops(
    case: &Case,
    dir: &Path,
    camcraft: Option<&Path>,
    ops: &[nc::Op],
) -> Result<Output, String> {
    let prof = profile(case, dir, camcraft)?;
    check::run(ops, &case.op, &case.tool, &prof, &case.tolerance)
}

/// A case with its result, or with why its program was refused.
pub type Ran = (Case, Result<Output, String>);

/// Reads the files of the case at `path` and runs the check. A program
/// that the reader refuses is a result of its own, not an error of the case.
pub fn run_file(path: &Path, camcraft: Option<&Path>) -> Result<Ran, String> {
    let dir = match path.parent() {
        Some(d) if !d.as_os_str().is_empty() => d,
        _ => Path::new("."),
    };
    let case = Case::parse(&read(path)?)?;
    let text = read(&resolve(dir, camcraft, &case.nc)?)?;
    let out = match nc::read(&text, case.diameter) {
        Ok(ops) => Ok(check_ops(&case, dir, camcraft, &ops)?),
        Err(refused) => Err(refused),
    };
    Ok((case, out))
}

#[cfg(test)]
#[path = "case_tests.rs"]
mod tests;
