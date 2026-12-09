//! The per-case report, as JSON (for tools) and as text (for people).
//! Source: our own design.

use std::fmt::Write as _;

use serde::Serialize;

use crate::advice::Origin;
use crate::case::{Case, Tolerances};
use crate::findings::{Finding, Kind, PathStats, StockStats};

#[derive(Debug, Clone, Serialize)]
pub struct CaseReport {
    pub case: String,
    /// Drop-cutter check of the posted NC program.
    pub nc: Option<PathCheck>,
    /// Drop-cutter check of CamCraft's CL moves (before the post).
    pub cl: Option<PathCheck>,
    /// CAMotics cut stock against the part.
    pub sim: Option<StockCheck>,
    /// Problems that stopped one of the checks.
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PathCheck {
    pub stats: PathStats,
    pub findings: Vec<Finding>,
    pub seconds: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct StockCheck {
    /// NC lines that were rewritten for the simulator.
    pub rewritten_lines: Vec<usize>,
    pub stats: StockStats,
    pub findings: Vec<Finding>,
    pub sim_seconds: f64,
    pub compare_seconds: f64,
}

impl CaseReport {
    pub fn finding_count(&self) -> usize {
        self.nc.as_ref().map_or(0, |c| c.findings.len())
            + self.cl.as_ref().map_or(0, |c| c.findings.len())
            + self.sim.as_ref().map_or(0, |c| c.findings.len())
    }
}

/// All findings of a case report in the shared form (CamCraftLabs#34), most
/// serious first. `case` and `tol` come from the case file that the report
/// was made with.
pub fn shared(r: &CaseReport, case: &Case, tol: &Tolerances) -> Vec<findings::Finding> {
    let mut out = Vec::new();
    let checks = [
        (Origin::Nc, r.nc.as_ref().map(|c| &c.findings)),
        (Origin::Cl, r.cl.as_ref().map(|c| &c.findings)),
        (Origin::Sim, r.sim.as_ref().map(|c| &c.findings)),
    ];
    for (origin, list) in checks {
        for f in list.into_iter().flatten() {
            out.push(f.to_shared(case, tol, origin, &case.nc));
        }
    }
    out.sort_by_key(|f| f.severity);
    out
}

/// Text form; at most `limit` findings per check are listed.
pub fn text(reports: &[CaseReport], limit: usize) -> String {
    let mut s = String::new();
    for r in reports {
        let _ = writeln!(s, "== {} ({} findings)", r.case, r.finding_count());
        for (name, c) in [("nc", &r.nc), ("cl", &r.cl)] {
            let Some(c) = c else { continue };
            let st = &c.stats;
            let _ = writeln!(
                s,
                "{name}: {} feed moves, {} samples, min margin {:+.4} mm, {} below drop Z, {} beyond tolerance ({} within the op tolerance); {} rapid samples, min margin {:+.4} mm; {} findings, {:.1} s",
                st.feed_moves,
                st.samples,
                st.min_margin,
                st.below,
                st.below_tol,
                st.within_op_tolerance,
                st.rapid_samples,
                st.min_rapid_margin,
                c.findings.len(),
                c.seconds
            );
            if let Some(n) = simultaneous_note(name, c) {
                let _ = writeln!(s, "{n}");
            }
            findings(&mut s, name, &c.findings, limit);
        }
        if let Some(c) = &r.sim {
            let st = &c.stats;
            let _ = writeln!(
                s,
                "sim: {} vertices, max inside {:.3} mm, max outside {:.3} mm, gouge {} / leftover {} / unreachable {} vertices, {} findings, sim {:.1} s, compare {:.1} s",
                st.vertices,
                st.max_inside,
                st.max_outside,
                st.gouge_vertices,
                st.leftover_vertices,
                st.unreachable_vertices,
                c.findings.len(),
                c.sim_seconds,
                c.compare_seconds
            );
            findings(&mut s, "sim", &c.findings, limit);
        }
        for e in &r.errors {
            let _ = writeln!(s, "error: {e}");
        }
    }
    s
}

/// The moves a check did not sample (CamCraftLabs#129), one line per case
/// and path, for every output format: a finding list alone would not show
/// them.
pub fn notes(reports: &[CaseReport]) -> Vec<String> {
    let mut out = Vec::new();
    for r in reports {
        for (name, c) in [("nc", &r.nc), ("cl", &r.cl)] {
            if let Some(n) = c.as_ref().and_then(|c| simultaneous_note(name, c)) {
                out.push(format!("{}: {n}", r.case));
            }
        }
    }
    out
}

fn simultaneous_note(name: &str, c: &PathCheck) -> Option<String> {
    let n = c.stats.simultaneous_moves;
    (n > 0).then(|| {
        format!(
            "{name}: {n} feed moves turn the part while they cut: not drop-cutter checked here (the multi-axis check covers them); their end axes are compared with the CL"
        )
    })
}

fn findings(s: &mut String, src: &str, f: &[Finding], limit: usize) {
    for x in f.iter().take(limit) {
        let unit = if x.kind == Kind::AxisMismatch {
            "deg"
        } else {
            "mm"
        };
        let line = x.line.map_or(String::new(), |l| format!(" line {l}"));
        let op = if x.op.is_empty() {
            String::new()
        } else {
            format!(" [{}]", x.op)
        };
        let _ = writeln!(
            s,
            "  {src} {:?}{line}{op} at X{:.3} Y{:.3} Z{:.3} depth {:.3} {} ({} points)",
            x.kind, x.at[0], x.at[1], x.at[2], x.depth, unit, x.count
        );
    }
    if f.len() > limit {
        let _ = writeln!(s, "  ... {} more", f.len() - limit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::findings::Kind;

    #[test]
    fn text_lists_findings_and_truncates() {
        let f = |line| Finding {
            kind: Kind::Gouge,
            op: "R".into(),
            line: Some(line),
            at: [1.0, 2.0, 3.0],
            depth: 0.5,
            count: 4,
        };
        let r = CaseReport {
            case: "c".into(),
            nc: Some(PathCheck {
                stats: PathStats::default(),
                findings: vec![f(7), f(8), f(9)],
                seconds: 1.0,
            }),
            cl: None,
            sim: None,
            errors: vec!["boom".into()],
        };
        let t = text(std::slice::from_ref(&r), 2);
        assert!(t.contains("== c (3 findings)"));
        assert!(
            t.contains("nc Gouge line 7 [R] at X1.000 Y2.000 Z3.000 depth 0.500 mm (4 points)")
        );
        assert!(t.contains("... 1 more"));
        assert!(t.contains("error: boom"));
        let j = serde_json::to_string(&r).expect("json");
        assert!(j.contains("\"kind\":\"gouge\""));
    }

    #[test]
    fn unsampled_turning_moves_are_named_in_every_format() {
        let check = |n| PathCheck {
            stats: PathStats {
                simultaneous_moves: n,
                ..PathStats::default()
            },
            findings: vec![],
            seconds: 0.0,
        };
        let r = CaseReport {
            case: "multiaxis/wrapped".into(),
            nc: Some(check(9395)),
            cl: Some(check(0)),
            sim: None,
            errors: vec![],
        };
        let n = notes(std::slice::from_ref(&r));
        assert_eq!(n.len(), 1);
        assert!(n[0].starts_with("multiaxis/wrapped: nc: 9395 feed moves turn the part"));
        assert!(text(std::slice::from_ref(&r), 5).contains("nc: 9395 feed moves turn the part"));
        let j = serde_json::to_string(&r).expect("json");
        assert!(j.contains("\"simultaneous_moves\":9395"));
    }

    #[test]
    fn text_uses_degrees_for_an_axis_mismatch() {
        let r = CaseReport {
            case: "c".into(),
            nc: Some(PathCheck {
                stats: PathStats::default(),
                findings: vec![Finding {
                    kind: Kind::AxisMismatch,
                    op: "Front pocket".into(),
                    line: Some(14),
                    at: [10.243, -40.0, 12.743],
                    depth: 10.0,
                    count: 17,
                }],
                seconds: 1.0,
            }),
            cl: None,
            sim: None,
            errors: vec![],
        };
        let t = text(std::slice::from_ref(&r), 20);
        assert!(t.contains(
            "nc AxisMismatch line 14 [Front pocket] at X10.243 Y-40.000 Z12.743 depth 10.000 deg (17 points)"
        ));
    }
}
