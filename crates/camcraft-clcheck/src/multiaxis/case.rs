//! A multi-axis case as TOML data: the machine, the posted program, the part
//! mesh, the tool and holder, the stock and fixtures, and the tolerances.
//! Relative paths are read from the folder of the case file. Source: our own
//! design; the tool fields are the names of CamCraft's tool entity.

use std::path::Path;

use crate::error::Error;

use serde::Deserialize;

use super::check::{self, Output, Scene, Tolerances};
use super::interp::Limits;
use super::kin::Kinematics;
use super::program;
use super::shapes::{Assembly, Obstacle, ToolSpec};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub name: String,
    /// CamCraft machine definition (`.mch`).
    pub machine: String,
    /// The posted NC program.
    pub nc: String,
    /// The part as an OBJ mesh (closed).
    pub part: String,
    pub tool: ToolSpec,
    #[serde(default)]
    pub tolerance: Tol,
    pub stock: Option<Solid>,
    #[serde(default)]
    pub fixture: Vec<Solid>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Tol {
    /// Gouge depth that is a finding, mm.
    pub gouge: f64,
    /// Closest approach of holder or tool to a fixture, holder to part, mm.
    pub clearance: f64,
    /// Chord error of the far end of the tool between samples, mm.
    pub chord: f64,
    /// Longest step of the tip, mm.
    pub max_step: f64,
    /// Most poses to test; the sampling is coarsened (and the report says so) above it.
    pub budget: usize,
}

impl Default for Tol {
    fn default() -> Self {
        Tol {
            gouge: 0.01,
            clearance: 0.1,
            chord: 0.01,
            max_step: 1.0,
            budget: 2_000_000,
        }
    }
}

impl Tol {
    /// Refuses a value that is not finite and positive (and a zero budget).
    pub fn validate(&self) -> Result<(), Error> {
        let v = [
            ("gouge", self.gouge),
            ("clearance", self.clearance),
            ("chord", self.chord),
            ("max_step", self.max_step),
        ];
        for (name, x) in v {
            if !x.is_finite() || x <= 0.0 {
                return Err(Error::Case(format!(
                    "tolerance {name} must be finite and greater than 0, not {x}"
                )));
            }
        }
        if self.budget == 0 {
            return Err(Error::Case(
                "tolerance budget must be greater than 0".into(),
            ));
        }
        Ok(())
    }
}

/// A fixed solid: `shape` is `box` (`min`, `max`), `cylinder_z` (`base`,
/// `radius`, `height`) or `obj` (`file`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Solid {
    #[serde(default)]
    pub name: String,
    pub shape: String,
    pub min: Option<[f64; 3]>,
    pub max: Option<[f64; 3]>,
    pub base: Option<[f64; 3]>,
    pub radius: Option<f64>,
    pub height: Option<f64>,
    pub file: Option<String>,
}

impl Case {
    pub fn parse(text: &str) -> Result<Case, Error> {
        toml::from_str(text).map_err(|e| Error::Case(format!("case: {e}")))
    }
}

impl Solid {
    pub(crate) fn build(&self, dir: &Path) -> Result<Obstacle, Error> {
        let need = |what: &str| {
            Error::Shape(format!(
                "solid {:?}: {} needs {what}",
                self.name, self.shape
            ))
        };
        match self.shape.as_str() {
            "box" => Obstacle::cuboid(
                self.min.ok_or_else(|| need("min"))?,
                self.max.ok_or_else(|| need("max"))?,
            ),
            "cylinder_z" => Obstacle::cylinder_z(
                self.base.ok_or_else(|| need("base"))?,
                self.radius.ok_or_else(|| need("radius"))?,
                self.height.ok_or_else(|| need("height"))?,
            ),
            "obj" => {
                let f = self.file.as_ref().ok_or_else(|| need("file"))?;
                Obstacle::from_obj(&read(&dir.join(f))?)
            }
            s => Err(Error::Shape(format!(
                "solid {:?}: unknown shape {s:?}",
                self.name
            ))),
        }
    }
}

fn read(p: &Path) -> Result<String, Error> {
    std::fs::read_to_string(p).map_err(|e| Error::Io {
        path: p.to_path_buf(),
        source: e,
    })
}

/// Reads the files of the case at `path` and runs the checks. When the reader
/// refuses a line, the moves before it are checked and `Output::refused` says
/// why the rest is not.
pub fn run_file(path: &Path) -> Result<(Case, Output), Error> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let dir = if dir.as_os_str().is_empty() {
        Path::new(".")
    } else {
        dir
    };
    let case = Case::parse(&read(path)?)?;
    let nc = read(&dir.join(&case.nc))?;
    let out = run_until(&case, dir, &nc)?;
    Ok((case, out))
}

/// Runs `case` on the program text `nc` (the case's own files otherwise,
/// from `dir`): the seeded faults of the tests change only the program. A
/// program with a refused line is an error.
pub fn run_with(case: &Case, dir: &Path, nc: &str) -> Result<Output, Error> {
    run_until(case, dir, nc)?.whole()
}

fn run_until(case: &Case, dir: &Path, nc: &str) -> Result<Output, Error> {
    case.tolerance.validate()?;
    let kin = Kinematics::from_mch(&read(&dir.join(&case.machine))?)?;
    let (waypoints, refused) = program::read_until(nc, &kin);
    let tool = Assembly::new(&case.tool)?;
    let mut fixtures = Vec::new();
    for (i, s) in case.fixture.iter().enumerate() {
        let name = if s.name.is_empty() {
            format!("fixture {}", i + 1)
        } else {
            s.name.clone()
        };
        fixtures.push((name, s.build(dir)?));
    }
    let stock = case.stock.as_ref().map(|s| s.build(dir)).transpose()?;
    let scene = Scene {
        part: Obstacle::from_obj(&read(&dir.join(&case.part))?)?,
        stock,
        fixtures,
    };
    let t = &case.tolerance;
    let want = Limits {
        tolerance: t.chord,
        max_step: t.max_step,
        reach: tool.reach,
    };
    let (lim, coarsened) = check::plan(&waypoints, want, t.budget)?;
    let tol = Tolerances {
        gouge: t.gouge,
        clearance: t.clearance,
    };
    let mut out = check::run(&waypoints, &kin, &tool, &scene, &tol, &lim)?;
    out.stats.coarsened = coarsened;
    out.refused = refused.map(|e| e.to_string());
    Ok(out)
}

#[cfg(test)]
#[path = "case_tests.rs"]
mod tests;
