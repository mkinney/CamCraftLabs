//! Catalog cases: one operation of a CamCraft project against the two
//! reference offsets of its boundary. This file finds the boundary and the
//! references; `modes.rs` compares. Source: our own design (CamCraftLabs#24).

use std::fs;
use std::path::Path;

use crate::camproj::{self, Op};
use crate::cases::{CaseFile, CatalogCase, operation_circle, slot_region};
use crate::coverage::Gouge;
use crate::geom::Loop;
use crate::modes::{Guard, inside_mode, loops_mode, on_mode};
use crate::obj::{extreme, floor_region, open_side};
use crate::offset::{Reference, Region, offset};
use crate::paths::Air;
use crate::run::{Row, Status};

/// The regions to offset. One for most boundaries; a sketch gives one for
/// each closed chain, because an operation cuts each chain of a sketch on its
/// own (two chains that overlap are not merged).
fn regions(
    f: &CaseFile,
    c: &CatalogCase,
    op: &Op,
    project: &str,
    dir: &Path,
) -> Result<Vec<Region>, String> {
    let sag = f.tolerance.sag;
    Ok(match c.boundary.as_str() {
        "slot" => vec![slot_region(&op.params, sag)?],
        "circle" => vec![operation_circle(&op.params, c.hole, sag)?],
        "sketch" => {
            let name = c.sketch.as_deref().ok_or("sketch needs the sketch name")?;
            camproj::sketch_loops(project, name)?
                .into_iter()
                .map(|outer| Region {
                    outer,
                    holes: vec![],
                })
                .collect()
        }
        "obj_floor" => {
            let (Some(path), Some(z)) = (&c.obj, c.floor_z) else {
                return Err("obj_floor needs obj and floor_z".into());
            };
            let text = fs::read_to_string(dir.join(path)).map_err(|e| format!("{path}: {e}"))?;
            let r = floor_region(&text, z)?;
            vec![match (&c.open_side, c.open_extend) {
                (Some(s), Some(e)) => open_side(r, &text, s, e)?,
                _ => r,
            }]
        }
        other => return Err(format!("unknown boundary kind {other:?}")),
    })
}

/// All regions as one, for the picture only.
fn drawn(regs: &[Region]) -> Region {
    Region {
        outer: regs.first().map(|r| r.outer.clone()).unwrap_or_default(),
        holes: regs
            .iter()
            .skip(1)
            .map(|r| r.outer.clone())
            .chain(regs.iter().flat_map(|r| r.holes.iter().cloned()))
            .collect(),
    }
}

/// The reference rings: the region offset by `delta`, then by `delta` minus
/// each further `step`, until nothing is left.
fn rings(
    r: &Region,
    delta: f64,
    step: f64,
    sag: f64,
    with: Reference,
) -> Result<Vec<Loop>, String> {
    let mut out = Vec::new();
    for k in 0..200 {
        let l = offset(r, delta - step * f64::from(k), sag, with)?;
        if l.is_empty() {
            return Ok(out);
        }
        out.extend(l);
    }
    Err("more than 200 rings: is the stepover near zero?".into())
}

/// The spacing of the rings of a `rings` case. A `step_param` is a fraction
/// of the tool diameter (0 to 1); a value outside that range is probably in
/// mm and is refused. `stepover` is in mm.
fn ring_step(c: &CatalogCase, op: &Op) -> Result<f64, String> {
    let (key, k) = match &c.step_param {
        Some(p) => (p.as_str(), op.tool_diameter),
        None => ("stepover", 1.0),
    };
    let raw = op.params[key].as_f64();
    if c.step_param.is_some() && raw.is_some_and(|s| s > 1.0) {
        return Err(format!(
            "rings: {key} is {raw:?}; a step_param is a fraction of the tool diameter, not mm"
        ));
    }
    let step = raw.map(|s| s * k).filter(|s| *s > 0.0);
    step.ok_or_else(|| format!("rings: the operation has no {key}"))
}

pub fn run_catalog(f: &CaseFile, c: &CatalogCase, dir: &Path) -> Result<Row, String> {
    let sag = f.tolerance.sag;
    let text =
        fs::read_to_string(dir.join(&c.camproj)).map_err(|e| format!("{}: {e}", c.camproj))?;
    let op = camproj::read(&text, &c.op, sag)?;
    if c.boundary == "none" {
        // The operation must exist even if it makes no offset path: a renamed
        // operation is an error row, not a quiet "not an offset".
        // The case file refused a `none` without a reason (CaseFile::parse).
        return Ok(Row {
            name: c.name.clone(),
            what: "no offset path".into(),
            status: Status::NotOffset(c.triage.clone().unwrap_or_default()),
            worst: 0.0,
            details: vec![],
            svg: None,
        });
    }
    let regs = regions(f, c, &op, &text, dir)?;
    let reg = drawn(&regs);
    let air = match (&c.open_side, &c.obj) {
        (Some(side), Some(path)) => {
            let text = fs::read_to_string(dir.join(path)).map_err(|e| format!("{path}: {e}"))?;
            let (axis, sign, limit) = extreme(&text, side)?;
            Some(Air { axis, sign, limit })
        }
        _ => None,
    };
    let reach = op.tool_diameter / 2.0 + op.stock_to_leave;
    let delta = match c.side.as_str() {
        "inside" => -reach,
        "outside" => reach,
        _ => 0.0,
    };
    // A lead must not cut into the model: on the wrong side of the boundary,
    // or nearer to it than the tool reach.
    let gouge = match c.side.as_str() {
        "edge" => None,
        side => Some(Gouge {
            boundary: std::iter::once(reg.outer.clone())
                .chain(reg.holes.iter().cloned())
                .collect(),
            inside: side == "inside",
            min_dist: (reach - f.tolerance.hausdorff).max(0.0),
        }),
    };
    let guard = Guard {
        air,
        gouge: gouge.as_ref(),
    };
    let refs: Vec<(Reference, Vec<Loop>)> = Reference::ALL
        .iter()
        .map(|&r| {
            let mut all = Vec::new();
            for g in &regs {
                all.extend(if c.mode == "rings" {
                    rings(g, delta, ring_step(c, &op)?, sag, r)?
                } else {
                    offset(g, delta, sag, r)?
                });
            }
            Ok((r, all))
        })
        .collect::<Result<_, String>>()?;
    let fd = match c.mode.as_str() {
        "on" => on_mode(f, c, &op, &reg, &refs, 0.0, guard),
        // A link from one ring to the next is up to two ring spacings long.
        "rings" => on_mode(f, c, &op, &reg, &refs, 2.0 * ring_step(c, &op)?, guard),
        "inside" => inside_mode(f, c, &op, &reg, &refs, air),
        _ => loops_mode(f, c, &op, &reg, &refs)?,
    };
    let status = match (fd.ok, &c.triage) {
        (true, _) => Status::Agree,
        (false, Some(t)) => Status::Triaged(t.clone()),
        (false, None) => Status::Differ,
    };
    Ok(Row {
        name: c.name.clone(),
        what: format!(
            "mode {}, {}; tool {} mm, stock to leave {} mm, offset {delta} mm, against clipper2 and i_overlay",
            c.mode, fd.note, op.tool_diameter, op.stock_to_leave
        ),
        status,
        worst: fd.worst,
        details: fd.details,
        svg: fd.svg,
    })
}
