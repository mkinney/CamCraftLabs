//! The posted-output checks of `audit_project` (CamCraftLabs#19): every
//! operation has a section in the posted program, the program's time in
//! the air against its time cutting, and every retract hop reaches the
//! operation's clearance height. Provenance: our own efficiency and sanity
//! checks on the posted program (RS-274 subset, read by `crate::nc`) and
//! on the project's own height data; the nominal rapid and the air-to-cut
//! ratio are our own assumptions, stated in the finding.

use findings::{Finding, Severity};

use crate::audit_project::{Spec, build};
use crate::heights::Frames;
use crate::nc::{NcMove, Program, Unit};

/// The operation kinds the posted checks judge: 3-axis milling. Any other
/// kind (turning, EDM, multi-axis, probing) turns the time and retract
/// checks off for the whole program: their heights and feeds mean other
/// things there, and the catalog run confirms the guard. The same guard
/// covers the programs whose positions the reader cannot trust (a canned
/// cycle, G18/G19, an unknown or decimal G word: `Program::exact`) and the
/// projects whose posted frame is not known (more than one `wcs` entity:
/// `Frames::multi_wcs`).
pub(crate) const MILL3: [&str; 16] = [
    "adaptive2_d",
    "pocket",
    "contour",
    "chamfer2_d",
    "deburr",
    "engrave",
    "trace",
    "drill",
    "face",
    "bore",
    "circular",
    "thread",
    "slot",
    "trochoidal_slot",
    "pocket3d",
    "finish3d",
];

/// The rapid of a program that does not state one, mm/min: a common
/// machining-centre rapid. Our own assumption; the finding says so.
const NOMINAL_RAPID: f64 = 5000.0;

/// Air time above this many times the cut time is reported. Our own
/// efficiency criterion; the catalog's 3-axis programs sit at 0.24 or less.
const AIR_TO_CUT: f64 = 3.0;

/// Slack for the program's own rounding (its values carry 3 decimals).
const SLACK: f64 = 0.002;

/// One operation's posted-output data, resolved from the project.
pub struct OpHeights {
    pub name: String,
    pub kind: String,
    /// The resolved `clearance_z`, in part coordinates.
    pub clearance: Option<f64>,
    /// True when the operation states a `retract_z` (its own lower retract
    /// height: a retract to it is by design, so the retract check is off).
    pub has_retract: bool,
}

/// The findings of the posted program `prog` (shown as `nc_label`) against
/// the project's operations and frames. `label` is the project file.
pub fn check(
    label: &str,
    nc_label: &str,
    prog: &Program,
    frames: &Frames,
    ops: &[OpHeights],
    project_units: Option<Unit>,
    project_program: Option<u32>,
) -> Vec<Finding> {
    let mut out: Vec<Finding> = Vec::new();
    out.extend(crate::program_checks::check(
        label,
        nc_label,
        prog,
        ops,
        project_units,
        project_program,
    ));
    for op in ops {
        if !prog.sections.iter().any(|s| {
            crate::program_checks::section_owner(s, ops).is_some_and(|owner| owner.name == op.name)
        }) {
            out.push(nc(build(label, missing_section(&op.name)), nc_label));
        }
    }
    if prog.rotary
        || prog.units == Some(Unit::Inch)
        || !prog.exact
        || frames.stock.is_none()
        || frames.multi_wcs
        || ops.is_empty()
    {
        return out;
    }
    if !ops.iter().all(|o| MILL3.contains(&o.kind.as_str())) {
        return out;
    }
    out.extend(time(label, nc_label, prog, frames));
    out.extend(retracts(label, nc_label, prog, frames, ops));
    out
}

/// Every finding of the posted checks cites the program, not the project
/// file: the program is the project's own posted output.
fn nc(mut f: Finding, nc_label: &str) -> Finding {
    f.why.source.document = Some(format!("{nc_label} (the program the project posted)"));
    f
}

fn missing_section(op: &str) -> Spec<'static> {
    Spec {
        rule: "PRJ-NC-01",
        severity: Severity::WillFail,
        what: format!("operation `{op}` has no section in the posted program"),
        detail: format!("operation {op}"),
        why: "The posted program is what the machine runs; an operation with no section was not posted, so its cut is missing from the part.".into(),
        values: None,
        fixes: vec![("Post the program again with every operation.", "None for the result; a stale program is the usual cause.")],
    }
}

/// The length of one move, mm: the chord of a straight move, the arc of a
/// circular one (with its Z rise).
fn length(m: &NcMove) -> f64 {
    let dz = m.to[2] - m.from[2];
    match &m.arc {
        None => (m.to[0] - m.from[0]).hypot(m.to[1] - m.from[1]).hypot(dz),
        Some((center, ccw)) => {
            let r = (m.from[0] - center[0]).hypot(m.from[1] - center[1]);
            if r < 1e-9 {
                return dz.abs();
            }
            let a0 = (m.from[1] - center[1]).atan2(m.from[0] - center[0]);
            let a1 = (m.to[1] - center[1]).atan2(m.to[0] - center[0]);
            let tau = std::f64::consts::PI * 2.0;
            let sweep = if *ccw {
                (a1 - a0).rem_euclid(tau)
            } else {
                (a0 - a1).rem_euclid(tau)
            };
            let sweep = if sweep < 1e-9 { tau } else { sweep };
            (r * sweep).hypot(dz)
        }
    }
}

/// The time in the air against the time cutting (PRJ-NC-02).
fn time(label: &str, nc_label: &str, prog: &Program, frames: &Frames) -> Vec<Finding> {
    let Some((_, stock_hi)) = frames.stock else {
        return Vec::new();
    };
    let mut cut = 0.0f64;
    let mut air = 0.0f64;
    for m in &prog.moves {
        let l = length(m);
        if m.rapid {
            air += l / NOMINAL_RAPID;
            continue;
        }
        let Some(f) = m.feed.filter(|f| *f > 0.0) else {
            continue;
        };
        if frames.to_part_z(m.to[2]) < stock_hi[2] - SLACK {
            cut += l / f;
        } else {
            air += l / f;
        }
    }
    if cut <= 0.0 || air <= AIR_TO_CUT * cut {
        return Vec::new();
    }
    vec![nc(
        build(
            label,
            Spec {
                rule: "PRJ-NC-02",
                severity: Severity::Costly,
                what: "the program spends far more time in the air than cutting".into(),
                detail: "posted program".into(),
                why: format!(
                    "Time in the air is rapid travel and feed moves above the stock top; cutting time is feed moves below it. The rapid is estimated at a nominal {NOMINAL_RAPID} mm/min because the program does not state the machine's rapid (our own assumption). A program that spends most of its time moving costs machine time without cutting."
                ),
                values: Some((
                    format!("air {:.0} s against cut {:.0} s", air * 60.0, cut * 60.0),
                    format!("air at most {AIR_TO_CUT} times the cut time"),
                )),
                fixes: vec![
                    (
                        "Re-approach and retract less: group the cuts, or raise the feeds of the air moves.",
                        "A lower retract height needs the fixtures to be clear of the path.",
                    ),
                    (
                        "Check that the operations really cut material here (see PRJ-OPS-04).",
                        "An operation that cuts air may still be needed for a later pass.",
                    ),
                ],
            },
        ),
        nc_label,
    )]
}

/// The retract hops that stop short of the clearance height (PRJ-NC-03).
fn retract(
    label: &str,
    nc_label: &str,
    prog: &Program,
    frames: &Frames,
    ops: &[OpHeights],
    op: &OpHeights,
    cz: f64,
) -> Option<Finding> {
    let mut first: Option<&NcMove> = None;
    let mut count = 0usize;
    for m in prog.moves.iter().filter(|m| {
        m.op.as_deref().is_some_and(|section| {
            crate::program_checks::section_owner(section, ops)
                .is_some_and(|owner| owner.name == op.name)
        })
    }) {
        if !m.rapid || m.to[2] - m.from[2] <= SLACK {
            continue;
        }
        if frames.to_part_z(m.from[2]) < cz - SLACK && frames.to_part_z(m.to[2]) < cz - SLACK {
            count += 1;
            first.get_or_insert(m);
        }
    }
    let m = first?;
    Some(nc(build(label, Spec {
        rule: "PRJ-NC-03",
        severity: Severity::Costly,
        what: format!(
            "operation `{}` retracts {} time(s) to less than its clearance height",
            op.name, count
        ),
        detail: format!("operation {}, NC line {}", op.name, m.line),
        why: "A retract that stops below the clearance height leaves the tool low; the travel that follows it can strike a fixture or a clamp, and the hop does not clear the cut it is leaving.".into(),
        values: Some((
            format!("retract to {:.3}", frames.to_part_z(m.to[2])),
            format!("clearance height {cz:.3}"),
        )),
        fixes: vec![
            ("Raise the retract to the clearance height (or give the operation a `retract_z` it means to use).", "A higher retract adds travel time."),
            ("Check the operation's clearance height itself (see PRJ-OPS-05).", "None; the two checks read different data."),
        ],
    }), nc_label))
}

fn retracts(
    label: &str,
    nc_label: &str,
    prog: &Program,
    frames: &Frames,
    ops: &[OpHeights],
) -> Vec<Finding> {
    ops.iter()
        .filter(|o| !o.has_retract)
        .filter_map(|o| {
            o.clearance
                .and_then(|cz| retract(label, nc_label, prog, frames, ops, o, cz))
        })
        .collect()
}

#[cfg(test)]
#[path = "posted_tests.rs"]
mod tests;
