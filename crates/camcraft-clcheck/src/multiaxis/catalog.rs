//! The multi-axis catalog cases of CamCraft (CamCraftLabs#23, #95): the
//! catalog programs with their own part meshes, run through the gouge and
//! collision check. The case data (the files, the tool entity of the project,
//! how the stock is fitted to the model, the pose budget) is TOML data; the
//! tool, the holder and the spindle body come from the `.camproj`, never from
//! the case file. Every finding a run may have is triaged with its reason in a
//! data file: a run fails on a finding that matches no entry (untriaged) and
//! on an entry that matches no finding (stale), so the list stays honest in
//! both directions. Source: our own design (docs/clcheck-multiaxis.md).

use std::path::Path;

use serde::Deserialize;

use super::case::{Solid, Tol};
use super::check::{self, Finding, Kind, Output, Scene, Tolerances};
use super::interp::Limits;
use super::kin::Kinematics;
use super::program;
use super::project::{self, Stock};
use super::shapes::{Assembly, Obstacle};
use crate::error::Error;

/// The catalog file: any number of cases.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    #[serde(rename = "case")]
    pub cases: Vec<Case>,
}

/// One catalog case. Every path is relative to the CamCraft checkout.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub name: String,
    /// The machine definition (`.mch`).
    pub machine: String,
    /// The posted NC program.
    pub nc: String,
    /// The CamCraft project: the tool entity, the spindle body and the stock.
    pub camproj: String,
    /// The part as an OBJ mesh (closed).
    pub part: String,
    /// The name of the tool entity the project mounts.
    pub tool: String,
    /// The tool centre point frame, for a machine whose `.mch` does not state
    /// `controller.rtcp`; the catalog test proves it against the project's CL
    /// moves. Omitted: the machine file and the leaning-head inference decide.
    #[serde(default)]
    pub rtcp: Option<bool>,
    #[serde(default)]
    pub tolerance: Tol,
    /// The stock, fitted to the part mesh as the case's build.camscript states
    /// (`fit_stock`); the project's stock entity is checked against it.
    #[serde(default)]
    pub stock: Option<StockFit>,
    /// Fixed solids (clamps, fixtures) of the setup: the whole tool assembly
    /// is kept clear of them. The catalog cases of CamCraft state none; the
    /// seeded-fault tests add one (CamCraftLabs#95).
    #[serde(default)]
    pub fixture: Vec<Solid>,
}

/// How the stock is fitted to the model: `box`, the model's bounding box grown
/// by `margin` on every side, or a `cylinder` on the stated axis, grown the
/// same way. The fit must reproduce the stock entity of the project.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StockFit {
    pub fit: String,
    #[serde(default)]
    pub margin: f64,
    /// The axis of a cylinder stock (`x`); ignored for a box.
    #[serde(default)]
    pub axis: Option<String>,
}

impl Catalog {
    pub fn parse(text: &str) -> Result<Catalog, Error> {
        toml::from_str(text).map_err(|e| Error::Case(format!("catalog: {e}")))
    }
}

/// Runs one catalog case from the CamCraft checkout at `root`. When the reader
/// refuses a line, the moves before it are checked and `Output::refused` says
/// why the rest is not.
pub fn run(root: &Path, c: &Case) -> Result<Output, Error> {
    let nc = read(&root.join(&c.nc))?;
    run_until(root, c, &nc)
}

/// Runs the catalog case `c` against the program text `nc` (the case's own
/// files otherwise, from `root`): the seeded faults of the tests change only
/// the program. A program with a refused line is an error.
pub fn run_with(root: &Path, c: &Case, nc: &str) -> Result<Output, Error> {
    run_until(root, c, nc)?.whole()
}

fn run_until(root: &Path, c: &Case, nc: &str) -> Result<Output, Error> {
    c.tolerance.validate()?;
    let kin = Kinematics::from_mch_with_rtcp(&read(&root.join(&c.machine))?, c.rtcp)?;
    let (waypoints, refused) = program::read_until(nc, &kin);
    let proj = read(&root.join(&c.camproj))?;
    let mut tool = Assembly::new(&project::tool(&proj, &c.tool)?)?;
    if let Some((d, l)) = project::spindle(&proj)? {
        tool = tool.with_spindle(d, l)?;
    }
    let part_text = read(&root.join(&c.part))?;
    let mut fixtures = Vec::new();
    for (i, s) in c.fixture.iter().enumerate() {
        let name = if s.name.is_empty() {
            format!("fixture {}", i + 1)
        } else {
            s.name.clone()
        };
        fixtures.push((name, s.build(root)?));
    }
    let scene = Scene {
        part: Obstacle::from_obj(&part_text)?,
        stock: stock_solid(&proj, c, &part_text)?,
        fixtures,
    };
    let t = &c.tolerance;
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
    if out.stats.poses != check::count(&waypoints, &lim) {
        return Err(Error::Case(format!(
            "case {}: the sampler made {} poses, the count said {}",
            c.name,
            out.stats.poses,
            check::count(&waypoints, &lim)
        )));
    }
    Ok(out)
}

/// The stock of the case, fitted to the part mesh the way its build.camscript
/// states, and checked against the stock entity of the project (the fit must
/// reproduce what CamCraft fitted).
fn read(p: &Path) -> Result<String, Error> {
    std::fs::read_to_string(p).map_err(|e| Error::Io {
        path: p.to_path_buf(),
        source: e,
    })
}

fn stock_solid(proj: &str, c: &Case, part_text: &str) -> Result<Option<Obstacle>, Error> {
    let Some(fit) = &c.stock else { return Ok(None) };
    if !(fit.margin.is_finite() && fit.margin >= 0.0) {
        return Err(Error::Case(format!(
            "case {}: the stock margin must be finite and at least 0",
            c.name
        )));
    }
    let (min, max) = Obstacle::obj_bounds(part_text)?;
    let extent = [0usize, 1, 2].map(|k| max[k] - min[k]);
    let centre = [0usize, 1, 2].map(|k| (min[k] + max[k]) / 2.0);
    let stated = project::stock(proj)?;
    match fit.fit.as_str() {
        "box" => {
            let lo = [
                min[0] - fit.margin,
                min[1] - fit.margin,
                min[2] - fit.margin,
            ];
            let hi = [
                max[0] + fit.margin,
                max[1] + fit.margin,
                max[2] + fit.margin,
            ];
            if let Some(Stock::Box { dx, dy, dz }) = stated {
                let want = [
                    extent[0] + 2.0 * fit.margin,
                    extent[1] + 2.0 * fit.margin,
                    extent[2] + 2.0 * fit.margin,
                ];
                for (got, expected, name) in [
                    (dx, want[0], "dx"),
                    (dy, want[1], "dy"),
                    (dz, want[2], "dz"),
                ] {
                    if (got - expected).abs() > 1e-6 {
                        return Err(Error::Case(format!(
                            "case {}: the project stock is {got} {name}, the fit gives {expected}",
                            c.name
                        )));
                    }
                }
            }
            Obstacle::cuboid(lo, hi).map(Some)
        }
        "cylinder" => {
            if fit.axis.as_deref() != Some("x") {
                return Err(Error::Case(format!(
                    "case {}: a cylinder stock needs axis = \"x\" (got {:?})",
                    c.name, fit.axis
                )));
            }
            let radius = extent[1].max(extent[2]) / 2.0 + fit.margin;
            let height = extent[0] + 2.0 * fit.margin;
            if let Some(Stock::Cylinder {
                diameter,
                height: h,
            }) = stated
                && ((diameter - 2.0 * radius).abs() > 1e-6 || (h - height).abs() > 1e-6)
            {
                return Err(Error::Case(format!(
                    "case {}: the project stock is {diameter} by {h}, the fit gives {} by {height}",
                    c.name,
                    2.0 * radius,
                )));
            }
            Obstacle::cylinder_x(centre, radius, height).map(Some)
        }
        s => Err(Error::Case(format!(
            "case {}: unknown stock fit {s:?}",
            c.name
        ))),
    }
}

/// The triage file: every finding a catalog run may have, with its reason.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Triage {
    #[serde(default, rename = "finding")]
    pub findings: Vec<TriageEntry>,
}

/// One triaged finding: the case, the finding kind (`gouge`, `holder_part`,
/// `holder_stock`, `fixture_touch`), the operation, the obstacle (`part`,
/// `stock` or a fixture name), the piece of the tool (`flutes`, `shank`,
/// `holder`, `spindle`), an optional depth bound and why the finding is
/// expected. A finding deeper than `max_depth` stays untriaged: the record is
/// a tolerance for a measured graze, not a blanket pass for the operation.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TriageEntry {
    pub case: String,
    pub kind: String,
    pub op: String,
    pub obstacle: String,
    pub piece: String,
    #[serde(default)]
    pub max_depth: Option<f64>,
    pub reason: String,
}

impl Triage {
    pub fn parse(text: &str) -> Result<Triage, Error> {
        toml::from_str(text).map_err(|e| Error::Case(format!("triage: {e}")))
    }

    /// Splits the findings of one case against the entries: the findings that
    /// match no entry (untriaged) and the entries that match no finding
    /// (stale). The match is on case, kind, operation, obstacle, piece and,
    /// when the entry states one, `max_depth`; the NC line is not part of the
    /// key, so a re-posted program that moves a finding to another line keeps
    /// its triage.
    pub fn split<'a>(
        &self,
        case: &str,
        findings: &'a [Finding],
    ) -> (Vec<&'a Finding>, Vec<&TriageEntry>) {
        let in_key = |e: &TriageEntry, f: &'a Finding| {
            e.case == case
                && e.op == f.op
                && e.obstacle == f.obstacle
                && e.piece == f.piece
                && e.kind == kind_str(f)
                && e.max_depth.is_none_or(|max| f.depth <= max + 1e-9)
        };
        let untriaged: Vec<&'a Finding> = findings
            .iter()
            .filter(|f| !self.findings.iter().any(|e| in_key(e, f)))
            .collect();
        let stale: Vec<&TriageEntry> = self
            .findings
            .iter()
            .filter(|e| e.case == case && !findings.iter().any(|f| in_key(e, f)))
            .collect();
        (untriaged, stale)
    }
}

fn kind_str(f: &Finding) -> String {
    match f.kind {
        Kind::Gouge => "gouge",
        Kind::HolderPart => "holder_part",
        Kind::HolderStock => "holder_stock",
        Kind::FixtureTouch => "fixture_touch",
    }
    .to_string()
}

#[cfg(test)]
#[path = "catalog_tests.rs"]
mod tests;
