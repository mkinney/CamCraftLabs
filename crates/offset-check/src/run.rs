//! Runs a case file: the hard cases (the two references against each other),
//! the catalog cases (CamCraft's path against both references), and the
//! seeded faults (each must be caught). Source: our own design
//! (CamCraftLabs#24).

use std::path::Path;

use crate::cases::{CaseFile, Fault, HardCase};
use crate::catalog::run_catalog;
use crate::compare::{Diff, Tol, compare};
use crate::geom::{Loop, reversed};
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
    /// The operation makes no offset path (a drill, a facing pass): nothing
    /// to compare, and the case file says why.
    NotOffset(String),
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

pub(crate) fn tol(f: &CaseFile) -> Tol {
    Tol {
        hausdorff: f.tolerance.hausdorff,
        density: f.tolerance.density,
    }
}

pub(crate) fn describe(d: &Diff, a: &str, b: &str) -> Vec<String> {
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

pub(crate) fn picture(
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
            closed: true,
        },
        Layer {
            label: a.0,
            colour: "#0072b2",
            dashed: false,
            loops: a.1,
            closed: true,
        },
        Layer {
            label: b.0,
            colour: "#d55e00",
            dashed: true,
            loops: b.1,
            closed: true,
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
