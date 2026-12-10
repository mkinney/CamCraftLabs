//! The cl-check result of a card (CamCraftLabs#181): reads the JSON report
//! that `cl-check run --json FILE` writes (the list of case reports of
//! `crates/cl-check/src/report.rs`) and turns it into one check of the card.
//! Source: our own design, after the nc-lint and formula checks of
//! `checks.rs`.
//!
//! The report is read with its own small types, not with the cl-check crate:
//! the card needs only the case, the findings and the errors, and does not
//! pull in the check engine. A test in `tests/clcheck.rs` writes a report
//! with cl-check's own serializer and reads it back here, so the two cannot
//! drift apart unseen.

use serde::Deserialize;

use crate::checks::{CheckResult, CheckStatus, not_run};

/// The name of the check on the card.
pub const NAME: &str = "cl-check";

/// Why the check is `not-run` when no report is given.
pub const NOT_RUN_WHY: &str = "no cl-check report given: run `cl-check run --json FILE` on the changed 3D outputs (needs the OpenCAMLib and CAMotics containers, docs/clcheck-report.md) and pass FILE with --clcheck-report; record-set.sh does it when RECORD_CLCHECK_HOST is set";

/// The kinds of finding that cl-check writes (`findings::Kind`, snake case).
/// A kind this list does not know is an error, not a silent line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Gouge,
    RapidGouge,
    StockToLeave,
    SimGouge,
    Leftover,
    AxisMismatch,
}

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Kind::Gouge => "gouge",
            Kind::RapidGouge => "rapid gouge",
            Kind::StockToLeave => "stock to leave",
            Kind::SimGouge => "simulated gouge",
            Kind::Leftover => "leftover",
            Kind::AxisMismatch => "axis mismatch",
        }
    }

    /// An axis mismatch is an angle between tool axes; every other depth is
    /// a distance past the surface.
    fn unit(self) -> &'static str {
        if self == Kind::AxisMismatch {
            "deg"
        } else {
            "mm"
        }
    }
}

#[derive(Debug, Deserialize)]
struct Finding {
    kind: Kind,
    op: String,
    line: Option<usize>,
    at: [f64; 3],
    depth: f64,
    count: usize,
}

/// One of the three checks of a case; only its findings are read.
#[derive(Debug, Deserialize)]
struct Part {
    findings: Vec<Finding>,
}

#[derive(Debug, Deserialize)]
struct CaseReport {
    case: String,
    nc: Option<Part>,
    cl: Option<Part>,
    sim: Option<Part>,
    errors: Vec<String>,
}

/// One finding as a cited line: case, check, where in the program, depth.
/// The NC check cites the program line; the CL check cites the CL move.
fn cite(case: &str, src: &str, f: &Finding) -> String {
    let at = match (src, f.line) {
        ("nc", Some(l)) => format!(" line {l}"),
        ("cl", Some(l)) => format!(" CL move {l}"),
        (_, Some(l)) => format!(" at {l}"),
        (_, None) => String::new(),
    };
    let op = if f.op.is_empty() {
        String::new()
    } else {
        format!(" [{}]", f.op)
    };
    format!(
        "{case}: {src} {}{at}{op} at X{:.3} Y{:.3} Z{:.3}, depth {:.3} {} ({} points)",
        f.kind.label(),
        f.at[0],
        f.at[1],
        f.at[2],
        f.depth,
        f.kind.unit(),
        f.count
    )
}

/// The check of a card from the text of a `cl-check run --json` report.
/// `pass` when every case ran and has no finding and no error; `fail` with
/// one cited line for each finding, and one line for each error (a check
/// that stopped did not pass). A report that is not that JSON, that names no
/// case, or that has a case with no check and no error, is an error.
pub fn check(json: &str) -> Result<CheckResult, String> {
    let cases: Vec<CaseReport> = serde_json::from_str(json)
        .map_err(|e| format!("cl-check report is not the JSON of `cl-check run --json`: {e}"))?;
    if cases.is_empty() {
        return Err("cl-check report names no case".to_string());
    }
    let mut lines = Vec::new();
    let (mut found, mut errors) = (0, 0);
    let (mut nc, mut cl, mut sim) = (0, 0, 0);
    for c in &cases {
        let parts = [("nc", &c.nc), ("cl", &c.cl), ("sim", &c.sim)];
        if parts.iter().all(|(_, p)| p.is_none()) && c.errors.is_empty() {
            return Err(format!(
                "cl-check report: case `{}` has no check result and no error",
                c.case
            ));
        }
        nc += usize::from(c.nc.is_some());
        cl += usize::from(c.cl.is_some());
        sim += usize::from(c.sim.is_some());
        for (src, part) in parts {
            for f in part.iter().flat_map(|p| p.findings.iter()) {
                lines.push(cite(&c.case, src, f));
                found += 1;
            }
        }
        for e in &c.errors {
            lines.push(format!("{}: error: {e}", c.case));
            errors += 1;
        }
    }
    let n = cases.len();
    let ran = format!("NC drop-cutter {nc}, CL drop-cutter {cl}, simulation {sim}");
    let status = if found + errors == 0 {
        CheckStatus::Pass
    } else {
        CheckStatus::Fail
    };
    Ok(CheckResult {
        name: NAME.to_string(),
        status,
        detail: format!("{n} case(s) checked ({ran}); {found} findings, {errors} errors"),
        files: Vec::new(),
        findings: lines,
    })
}

/// The check of a card: from the report when one is given, else `not-run`.
pub fn result(report: Option<&str>) -> Result<CheckResult, String> {
    match report {
        Some(json) => check(json),
        None => Ok(not_run(NAME, NOT_RUN_WHY)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn case(findings: &str, errors: &str) -> String {
        format!(
            r#"[{{"case":"3d/rest","nc":{{"stats":{{}},"findings":[{findings}],"seconds":1.0}},"cl":null,"sim":null,"errors":[{errors}]}}]"#
        )
    }

    const GOUGE: &str = r#"{"kind":"gouge","op":"3D Pocket D6 rest","line":2013,"at":[1.29,-11.137,8.0],"depth":6.0,"count":12}"#;

    #[test]
    fn no_finding_and_no_error_is_a_pass() {
        let r = check(&case("", "")).unwrap();
        assert_eq!(r.status, CheckStatus::Pass);
        assert!(r.findings.is_empty());
        assert_eq!(
            r.detail,
            "1 case(s) checked (NC drop-cutter 1, CL drop-cutter 0, simulation 0); 0 findings, 0 errors"
        );
    }

    #[test]
    fn a_finding_fails_with_its_cited_line() {
        let r = check(&case(GOUGE, "")).unwrap();
        assert_eq!(r.status, CheckStatus::Fail);
        assert_eq!(
            r.findings,
            vec![
                "3d/rest: nc gouge line 2013 [3D Pocket D6 rest] at X1.290 Y-11.137 Z8.000, depth 6.000 mm (12 points)"
            ]
        );
    }

    #[test]
    fn an_error_in_a_case_fails_and_is_listed() {
        let r = check(&case("", r#""docker exec failed""#)).unwrap();
        assert_eq!(r.status, CheckStatus::Fail);
        assert_eq!(r.findings, vec!["3d/rest: error: docker exec failed"]);
        assert!(r.detail.ends_with("0 findings, 1 errors"), "{}", r.detail);
    }

    #[test]
    fn cl_and_axis_findings_cite_their_own_units() {
        let f = r#"{"kind":"axis_mismatch","op":"","line":14,"at":[0,0,0],"depth":10.0,"count":1}"#;
        let json = format!(
            r#"[{{"case":"m","nc":null,"cl":{{"findings":[{f}]}},"sim":null,"errors":[]}}]"#
        );
        let r = check(&json).unwrap();
        assert_eq!(
            r.findings,
            vec![
                "m: cl axis mismatch CL move 14 at X0.000 Y0.000 Z0.000, depth 10.000 deg (1 points)"
            ]
        );
    }

    #[test]
    fn broken_reports_are_errors() {
        for bad in [
            "not json",
            "[]",
            r#"{"findings":[]}"#,
            r#"[{"case":"c","nc":null,"cl":null,"sim":null}]"#,
            r#"[{"case":"c","nc":null,"cl":null,"sim":null,"errors":[]}]"#,
            case(&GOUGE.replace("gouge", "wobble"), "").as_str(),
        ] {
            assert!(check(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn no_report_is_not_run_with_the_reason() {
        let r = result(None).unwrap();
        assert_eq!(r.status, CheckStatus::NotRun);
        assert_eq!(r.name, "cl-check");
        assert!(r.detail.contains("--clcheck-report"), "{}", r.detail);
    }
}
