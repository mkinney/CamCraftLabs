//! Combines posted-axis/CL-axis findings with the NC oracle result; source: our own design.

use crate::case::{Case, Tolerances};
use crate::findings::{Finding, Kind, PathStats};
use crate::report::PathCheck;
use crate::{Move, index, table};

/// A posted tool axis that differs from the CL axis, in the shared finding
/// form, at the NC block that holds the wrong rotary word. A tilt-head case
/// compares each operation's axis (`index::axis_mismatches`); a part-turning
/// 4th axis compares the posted pose of each feed block
/// (`table::axis_mismatches`, CamCraftLabs#129). The error names CL feed
/// moves that no posted block reaches (table cases only).
pub(crate) fn axis_findings(
    case: &Case,
    rotary: &[index::Rotary],
    nc: &[Move],
    cl: &[Move],
    tol: &Tolerances,
) -> (Vec<Finding>, Option<String>) {
    let (found, error) = if index::is_table(rotary) {
        table::axis_mismatches(rotary, nc, cl, tol.axis_degrees)
    } else {
        (index::axis_mismatches(nc, cl, tol.axis_degrees), None)
    };
    let findings = found
        .into_iter()
        .map(|m| Finding {
            kind: Kind::AxisMismatch,
            op: case.op[m.op].name.clone(),
            line: Some(m.line),
            at: m.at,
            depth: m.degrees,
            count: m.count,
        })
        .collect();
    (findings, error)
}

/// Adds the pure posted-axis/CL-axis findings to the NC report. If the
/// external drop-cutter oracle fails, those findings still appear in a partial
/// NC report beside the error; a clean oracle result is never replaced by one.
pub(crate) fn nc_oracle_result(
    result: Result<PathCheck, String>,
    axis: Vec<Finding>,
    feed_moves: usize,
) -> (Option<PathCheck>, Option<String>) {
    match result {
        Ok(mut check) => {
            check.findings.extend(axis);
            (Some(check), None)
        }
        Err(error) if axis.is_empty() => (None, Some(error)),
        Err(error) => (
            Some(PathCheck {
                stats: PathStats {
                    feed_moves,
                    ..PathStats::default()
                },
                findings: axis,
                seconds: 0.0,
            }),
            Some(error),
        ),
    }
}
