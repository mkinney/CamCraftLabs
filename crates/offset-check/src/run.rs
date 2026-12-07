//! Runs a case file: the hard cases (the two references against each other),
//! the catalog cases (CamCraft's path against both references), and the
//! seeded faults (each must be caught). Source: our own design
//! (CamCraftLabs#24).

use std::fs;
use std::path::Path;

use crate::camproj;
use crate::cases::{CaseFile, CatalogCase, Fault, HardCase, slot_region};
use crate::compare::{Diff, Tol, compare};
use crate::geom::{Loop, reversed};
use crate::obj::floor_region;
use crate::offset::{Reference, Region, offset};
use crate::svg::{Layer, render};

#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Agree,
    /// A difference that the case file explains.
    Triaged(String),
    /// A difference nobody has explained: a finding for review.
    Differ,
    /// A seeded fault the comparison did not catch.
    Missed,
    Caught,
    Error(String),
}

impl Status {
    pub fn is_failure(&self) -> bool {
        matches!(self, Status::Differ | Status::Missed | Status::Error(_))
    }
}

#[derive(Debug)]
pub struct Row {
    pub name: String,
    pub what: String,
    pub status: Status,
    /// Worst Hausdorff distance (mm) over the compared loops.
    pub worst: f64,
    /// One line for each disagreement, with numbers.
    pub details: Vec<String>,
    /// File name and content of the picture, for a difference.
    pub svg: Option<(String, String)>,
}

fn tol(f: &CaseFile) -> Tol {
    Tol {
        hausdorff: f.tolerance.hausdorff,
        density: f.tolerance.density,
    }
}

fn describe(d: &Diff, a: &str, b: &str) -> Vec<String> {
    let mut v = Vec::new();
    for p in &d.pairs {
        if p.reversed {
            v.push(format!(
                "loop {} of {a} and loop {} of {b} run opposite ways",
                p.reference, p.candidate
            ));
        }
        v.push(format!(
            "loop {} of {a} against loop {} of {b}: Hausdorff {:.4} mm at ({:.3}, {:.3})",
            p.reference, p.candidate, p.hausdorff, p.at[0], p.at[1]
        ));
    }
    v.extend(
        d.missing
            .iter()
            .map(|i| format!("loop {i} of {a} has no loop in {b}")),
    );
    v.extend(
        d.extra
            .iter()
            .map(|j| format!("loop {j} of {b} has no loop in {a}")),
    );
    v
}

fn picture(
    name: &str,
    region: &Region,
    a: (&str, &[Loop]),
    b: (&str, &[Loop]),
    d: &Diff,
) -> (String, String) {
    let bound: Vec<Loop> = std::iter::once(region.outer.clone())
        .chain(region.holes.iter().cloned())
        .collect();
    let worst = d
        .pairs
        .iter()
        .max_by(|x, y| x.hausdorff.total_cmp(&y.hausdorff));
    let layers = [
        Layer {
            label: "boundary",
            colour: "#888",
            dashed: true,
            loops: &bound,
        },
        Layer {
            label: a.0,
            colour: "#0072b2",
            dashed: false,
            loops: a.1,
        },
        Layer {
            label: b.0,
            colour: "#d55e00",
            dashed: true,
            loops: b.1,
        },
    ];
    let file = format!("{}.svg", name.replace(['/', ' '], "-"));
    (
        file,
        render(name, &layers, worst.map(|p| (p.at, p.hausdorff))),
    )
}

fn run_hard(f: &CaseFile, c: &HardCase) -> Result<(Row, Vec<Loop>), String> {
    let sag = f.tolerance.sag;
    let region = c.region(sag)?;
    let clip = offset(&region, c.delta, sag, Reference::Clipper2)?;
    let iov = offset(&region, c.delta, sag, Reference::IOverlay)?;
    let d = compare(&clip, &iov, &tol(f));
    let status = match (d.agrees(&tol(f)), &c.triage) {
        (true, _) => Status::Agree,
        (false, Some(t)) => Status::Triaged(t.clone()),
        (false, None) => Status::Differ,
    };
    let svg = (status != Status::Agree).then(|| {
        picture(
            &c.name,
            &region,
            ("clipper2", &clip),
            ("i_overlay", &iov),
            &d,
        )
    });
    let row = Row {
        name: c.name.clone(),
        what: format!(
            "{} (clipper2 {} loops, i_overlay {} loops)",
            c.note,
            clip.len(),
            iov.len()
        ),
        status,
        worst: d.worst(),
        details: if d.agrees(&tol(f)) {
            vec![]
        } else {
            describe(&d, "clipper2", "i_overlay")
        },
        svg,
    };
    Ok((row, clip))
}

fn run_catalog(f: &CaseFile, c: &CatalogCase, dir: &Path) -> Result<Row, String> {
    let sag = f.tolerance.sag;
    let text =
        fs::read_to_string(dir.join(&c.camproj)).map_err(|e| format!("{}: {e}", c.camproj))?;
    let op = camproj::read(&text, &c.op, sag)?;
    let region = match c.boundary.as_str() {
        "slot" => slot_region(&op.params, sag)?,
        "obj_floor" => {
            let (Some(path), Some(z)) = (&c.obj, c.floor_z) else {
                return Err("obj_floor needs obj and floor_z".into());
            };
            let text = fs::read_to_string(dir.join(path)).map_err(|e| format!("{path}: {e}"))?;
            floor_region(&text, z)?
        }
        other => return Err(format!("unknown boundary kind {other:?}")),
    };
    let delta = -(op.tool_diameter / 2.0 + op.stock_to_leave);
    if op.levels.is_empty() {
        return Err("the operation has no closed feed loop".into());
    }
    let refs: Vec<(Reference, Vec<Loop>)> = Reference::ALL
        .iter()
        .map(|&r| offset(&region, delta, sag, r).map(|l| (r, l)))
        .collect::<Result<_, _>>()?;
    // One closed loop for each chain of feed moves (see camproj.rs): the
    // loops at one Z level together are CamCraft's path for that level.
    let mut by_z: Vec<(f64, Vec<Loop>)> = Vec::new();
    for (z, lp) in &op.levels {
        match by_z.iter_mut().find(|(y, _)| y == z) {
            Some((_, v)) => v.push(lp.clone()),
            None => by_z.push((*z, vec![lp.clone()])),
        }
    }
    let (mut worst, mut details, mut svg, mut ok) = (0.0_f64, vec![], None, true);
    for (z, cand) in &by_z {
        for (r, loops) in &refs {
            let d = compare(loops, cand, &tol(f));
            worst = worst.max(d.worst());
            if !d.agrees(&tol(f)) {
                ok = false;
                details.extend(describe(&d, r.name(), &format!("CamCraft at Z {z}")));
                svg.get_or_insert_with(|| {
                    picture(&c.name, &region, (r.name(), loops), ("CamCraft", cand), &d)
                });
            }
        }
    }
    let status = match (ok, &c.triage) {
        (true, _) => Status::Agree,
        (false, Some(t)) => Status::Triaged(t.clone()),
        (false, None) => Status::Differ,
    };
    Ok(Row {
        name: c.name.clone(),
        what: format!(
            "{} Z levels, tool {} mm, stock to leave {} mm, offset {delta} mm, against clipper2 and i_overlay",
            by_z.len(),
            op.tool_diameter,
            op.stock_to_leave
        ),
        status,
        worst,
        details,
        svg,
    })
}

fn seeded(f: &CaseFile, x: &Fault, c: &HardCase, clip: &[Loop]) -> Result<Row, String> {
    let sag = f.tolerance.sag;
    let region = c.region(sag)?;
    let truth = offset(&region, c.delta, sag, Reference::IOverlay)?;
    let faulty: Vec<Loop> = match x.kind.as_str() {
        "wrong_distance" => offset(&region, c.delta + x.amount, sag, Reference::Clipper2)?,
        "drop_loop" => clip
            .iter()
            .take(clip.len().saturating_sub(1))
            .cloned()
            .collect(),
        _ => clip
            .iter()
            .enumerate()
            .map(|(i, l)| if i == 0 { reversed(l) } else { l.clone() })
            .collect(),
    };
    let d = compare(&truth, &faulty, &tol(f));
    let caught = !d.agrees(&tol(f));
    Ok(Row {
        name: format!("fault {}", x.name),
        what: format!("{} on case {}", x.kind, x.case),
        status: if caught {
            Status::Caught
        } else {
            Status::Missed
        },
        worst: d.worst(),
        details: describe(&d, "i_overlay", "faulty offset"),
        svg: None,
    })
}

/// Runs everything; a case that cannot run is a row with an error.
pub fn run(f: &CaseFile, catalog: Option<&Path>) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut clips: Vec<(String, Vec<Loop>)> = Vec::new();
    for c in &f.cases {
        match run_hard(f, c) {
            Ok((r, clip)) => {
                rows.push(r);
                clips.push((c.name.clone(), clip));
            }
            Err(e) => rows.push(error_row(&c.name, e)),
        }
    }
    for c in &f.catalog {
        rows.push(match catalog {
            None => error_row(&c.name, "no --catalog directory given".into()),
            Some(dir) => run_catalog(f, c, dir).unwrap_or_else(|e| error_row(&c.name, e)),
        });
    }
    for x in &f.fault {
        let found = f.cases.iter().find(|c| c.name == x.case);
        let clip = clips.iter().find(|(n, _)| *n == x.case).map(|(_, l)| l);
        rows.push(match (found, clip) {
            (Some(c), Some(l)) => seeded(f, x, c, l).unwrap_or_else(|e| error_row(&x.name, e)),
            _ => error_row(&x.name, format!("case {} did not run", x.case)),
        });
    }
    rows
}

fn error_row(name: &str, e: String) -> Row {
    Row {
        name: name.into(),
        what: String::new(),
        status: Status::Error(e),
        worst: 0.0,
        details: vec![],
        svg: None,
    }
}
