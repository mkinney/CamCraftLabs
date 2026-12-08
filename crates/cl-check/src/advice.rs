//! Conversion of a cl-check finding to the shared form of CamCraftLabs#34:
//! what, why it matters, severity, suggestions, rule id. The guidance text is
//! original, in our own words; the checks are described in docs/clcheck-report.md.

use findings::{Confidence, Location, Severity, Source, Suggestion, Why};

use crate::case::{Case, Tolerances};
use crate::findings::{Finding, Kind};

/// Which check a finding came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// The posted NC program (the line is an NC line).
    Nc,
    /// CamCraft's CL moves before the post (the line is a CL move index).
    Cl,
    /// The simulated cut stock (no line).
    Sim,
}

/// All kinds of finding, one rule each; for tests and for a rule list.
pub const ALL_KINDS: [Kind; 6] = [
    Kind::Gouge,
    Kind::RapidGouge,
    Kind::StockToLeave,
    Kind::SimGouge,
    Kind::Leftover,
    Kind::AxisMismatch,
];

/// The stable rule id of a kind, for a user to look up or turn off for a job.
pub fn rule_id(kind: Kind) -> &'static str {
    match kind {
        Kind::Gouge => "CLCHECK-GOUGE",
        Kind::RapidGouge => "CLCHECK-RAPID-GOUGE",
        Kind::StockToLeave => "CLCHECK-STOCK-TO-LEAVE",
        Kind::SimGouge => "CLCHECK-SIM-GOUGE",
        Kind::Leftover => "CLCHECK-LEFTOVER",
        Kind::AxisMismatch => "CLCHECK-AXIS-MISMATCH",
    }
}

fn sug(fix: &str, trade_off: &str, sure: bool) -> Suggestion {
    Suggestion {
        fix: fix.into(),
        trade_off: trade_off.into(),
        confidence: if sure {
            Confidence::Sure
        } else {
            Confidence::Unsure
        },
    }
}

/// Severity, what, why, limit and fixes of one kind.
struct Guide {
    severity: Severity,
    what: &'static str,
    why: &'static str,
    measure: &'static str,
    unit: &'static str,
    limit: f64,
    fixes: Vec<Suggestion>,
}

fn guide(kind: Kind, tol: &Tolerances, op_tol: f64) -> Guide {
    match kind {
        Kind::Gouge => Guide {
            severity: Severity::WillFail,
            what: "The tool tip goes below the part surface",
            why: "A cut below the surface removes material that belongs to the finished part, so the part is scrapped or needs repair.",
            measure: "below the surface",
            unit: "mm",
            limit: tol.gouge.max(op_tol),
            fixes: vec![
                sug(
                    "Recalculate the toolpath with a smaller path tolerance or a smaller stepover in this operation",
                    "A longer program and a longer cycle time",
                    true,
                ),
                sug(
                    "Use a smaller tool, or one with a smaller corner radius, if the tool shape is what reaches the surface",
                    "More passes and less rigidity",
                    false,
                ),
            ],
        },
        Kind::RapidGouge => Guide {
            severity: Severity::Unsafe,
            what: "A rapid move goes through the part surface",
            why: "A rapid runs at full machine speed with no chance to stop; a tool that meets the part there crashes, which can break the tool, the part and the spindle.",
            measure: "below the surface",
            unit: "mm",
            limit: tol.gouge,
            fixes: vec![
                sug(
                    "Raise the retract plane, or the clearance height of this operation, above the part",
                    "A little more air-cutting time on every retract",
                    true,
                ),
                sug(
                    "Change the move to a feed move down to the start of the cut",
                    "Slower approach, but the tool then meets the part at feed, which is safer than at rapid",
                    false,
                ),
            ],
        },
        Kind::StockToLeave => Guide {
            severity: Severity::Costly,
            what: "The tool cuts closer to the surface than the stock to leave of its operation",
            why: "A roughing or semi-finishing pass should leave a known layer for the finishing pass. When it leaves less, the finishing pass cuts an uneven layer, which costs tool life and surface quality.",
            measure: "short of the stock to leave",
            unit: "mm",
            limit: tol.stock_to_leave,
            fixes: vec![
                sug(
                    "Check the stock-to-leave value of the operation and recalculate the toolpath",
                    "Recalculation time only",
                    true,
                ),
                sug(
                    "Accept it if a later operation with a larger allowance finishes this region",
                    "The tool cannot tell whether a later operation covers the region",
                    false,
                ),
            ],
        },
        Kind::SimGouge => Guide {
            severity: Severity::WillFail,
            what: "The simulated cut stock goes into the part",
            why: "The simulation of all operations together removes material from inside the finished part, so the part is scrapped or needs repair. This check does not depend on one program line, so it also finds a fault that comes from two operations together.",
            measure: "inside the part",
            unit: "mm",
            limit: tol.sim_gouge,
            fixes: vec![
                sug(
                    "Find the operation that cuts in this region and recalculate it with a smaller tolerance",
                    "A longer program",
                    true,
                ),
                sug(
                    "Check the work offset and the tool length offset of the operations that reach this region",
                    "Needs a look at the setup, not only the program",
                    false,
                ),
            ],
        },
        Kind::Leftover => Guide {
            severity: Severity::Costly,
            what: "Material is left on the part where the tools could reach",
            why: "Material above the stock to leave, in a place that the tools of the program can reach, means that a region was missed. It needs a rework pass, or the part is out of tolerance.",
            measure: "above the stock to leave",
            unit: "mm",
            limit: tol.leftover,
            fixes: vec![
                sug(
                    "Add an operation, or widen the boundary of an existing one, to cover this region",
                    "More cycle time",
                    true,
                ),
                sug(
                    "Check that the stock model is right if the region is far from any cut",
                    "A wrong stock size would also show as leftover or gouge elsewhere",
                    false,
                ),
            ],
        },
        Kind::AxisMismatch => Guide {
            severity: Severity::WillFail,
            what: "The posted index angle gives a tool axis that differs from the CL axis of its operation",
            why: "A wrong index angle turns the part into the wrong tool frame. The cut is then in the wrong place, and a drop-cutter check alone reports it at cutting lines rather than at the block that holds the index word.",
            measure: "from the CL tool axis",
            unit: "deg",
            limit: tol.axis_degrees,
            fixes: vec![
                sug(
                    "Post the rotary angles that the machine solves for this operation, and check them against the CAM operation",
                    "A program edit and a new post run",
                    true,
                ),
                sug(
                    "Recalculate the operation with the indexed surface and tool axis it is meant to use",
                    "Recalculation time; this check compares with the CL path already in the project",
                    false,
                ),
            ],
        },
    }
}

impl Finding {
    /// The finding in the shared form. `file` is the NC program of the case.
    pub fn to_shared(
        &self,
        case: &Case,
        tol: &Tolerances,
        origin: Origin,
        file: &str,
    ) -> findings::Finding {
        let op_tol = case
            .op
            .iter()
            .find(|o| o.name == self.op)
            .map_or(0.0, |o| o.tolerance);
        let g = guide(self.kind, tol, op_tol);
        let (line, place) = match (origin, self.line) {
            (Origin::Nc, Some(l)) => (Some(l), String::new()),
            (Origin::Cl, Some(l)) => (None, format!("CL move {l}, ")),
            _ => (None, String::new()),
        };
        let op = if self.op.is_empty() {
            String::new()
        } else {
            format!("operation {}, ", self.op)
        };
        let position = if self.kind == Kind::AxisMismatch {
            "axis error at"
        } else {
            "deepest at"
        };
        let detail = format!(
            "{place}{op}{position} X{:.3} Y{:.3} Z{:.3}, {} point(s)",
            self.at[0], self.at[1], self.at[2], self.count
        );
        findings::Finding {
            tool: "cl-check".into(),
            rule_id: rule_id(self.kind).into(),
            severity: g.severity,
            what: g.what.into(),
            location: Location {
                file: (origin != Origin::Sim).then(|| file.to_string()),
                line,
                block: None,
                detail: Some(detail),
            },
            why: Why {
                text: g.why.into(),
                measured: Some(format!("{:.3} {} {}", self.depth, g.unit, g.measure)),
                limit: Some(format!("{:.3} {}", g.limit, g.unit)),
                source: Source {
                    document: Some("docs/clcheck-report.md".into()),
                    page: None,
                    ncfact: None,
                },
            },
            suggestions: g.fixes,
            no_safe_suggestion: None,
        }
    }
}

#[cfg(test)]
#[path = "advice_tests.rs"]
mod tests;
