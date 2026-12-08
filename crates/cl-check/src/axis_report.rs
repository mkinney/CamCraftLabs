//! Combines posted-axis/CL-axis findings with the NC oracle result; source: our own design.

use crate::case::{Case, Tolerances};
use crate::findings::{Finding, Kind, PathStats};
use crate::report::PathCheck;
use crate::{Move, MoveKind, index};

/// A posted tool axis that differs from the CL axis of its operation, in the
/// shared finding form. The point is the end of the NC block that holds the
/// wrong index word, in the part frame.
pub(crate) fn axis_findings(
    case: &Case,
    nc: &[Move],
    cl: &[Move],
    tol: &Tolerances,
) -> Vec<Finding> {
    index::axis_mismatches(nc, cl, tol.axis_degrees)
        .into_iter()
        .map(|m| {
            let count = nc
                .iter()
                .filter(|n| {
                    n.op == m.op
                        && n.kind == MoveKind::Feed
                        && index::key(n.axis) == index::key(m.nc_axis)
                })
                .count();
            Finding {
                kind: Kind::AxisMismatch,
                op: case.op[m.op].name.clone(),
                line: Some(m.line),
                at: m.at,
                depth: m.degrees,
                count,
            }
        })
        .collect()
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
