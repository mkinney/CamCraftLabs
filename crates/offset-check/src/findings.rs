//! The rows of a run as findings in the shared form (the `findings` crate,
//! CamCraftLabs#34): a difference, a triaged difference, a seeded fault that
//! was missed, and a case that could not run. A row that agrees, a fault that
//! was caught and an operation that makes no offset path give no finding.
//! Source: our own design (CamCraftLabs#24).

use findings::{Confidence, Finding, Location, Severity, Source, Suggestion, Why};

use crate::run::{Row, Status};

const TOOL: &str = "offset-check";
const DOC: &str = "docs/decisions/24-offset-check-catalog.md";

fn source() -> Source {
    Source {
        document: Some(DOC.into()),
        page: None,
        ncfact: None,
    }
}

fn suggest(fix: &str, trade_off: &str) -> Vec<Suggestion> {
    vec![Suggestion {
        fix: fix.into(),
        trade_off: trade_off.into(),
        confidence: Confidence::Unsure,
    }]
}

/// The first lines of a row's details, for the reason text.
fn lines(r: &Row) -> String {
    let mut s = r
        .details
        .iter()
        .take(3)
        .cloned()
        .collect::<Vec<_>>()
        .join("; ");
    if r.details.len() > 3 {
        s.push_str(&format!("; and {} more", r.details.len() - 3));
    }
    s
}

/// One finding for a row, or none.
pub fn finding(r: &Row, tolerance: f64) -> Option<Finding> {
    let catalog = r.name.starts_with("catalog/");
    let measured = Some(format!("{:.4} mm", r.worst));
    let limit = Some(format!("{tolerance} mm"));
    let (rule_id, severity, what, text, measured, limit, suggestions, none) = match &r.status {
        Status::Differ if catalog => (
            "OFFSET-CATALOG-DIFFER",
            Severity::WillFail,
            format!("{}: CamCraft's path and the reference offsets differ", r.name),
            format!(
                "The tool centre path of this operation is not where Clipper2 and i_overlay put an offset of its boundary. A path that is off by this much cuts into the part or leaves stock. {}",
                lines(r)
            ),
            measured,
            limit,
            suggest(
                "Open the picture in the report and compare the path with the part; if the path is wrong, report it to CamCraft's owner (nothing is filed without their OK)",
                "It takes a person's time, and the boundary rule of the case may be the part that is wrong",
            ),
            None,
        ),
        Status::Differ => (
            "OFFSET-REFERENCES-DISAGREE",
            Severity::Costly,
            format!("{}: Clipper2 and i_overlay differ", r.name),
            format!(
                "The two reference libraries offset the same boundary and do not agree, so neither can serve as the reference for this case. {}",
                lines(r)
            ),
            measured,
            limit,
            suggest(
                "Triage the case in the case file with the reason, or drop it",
                "A triaged case is no longer a check of that shape",
            ),
            None,
        ),
        Status::Triaged(t) => (
            "OFFSET-TRIAGED",
            Severity::Note,
            format!("{}: a difference that the case file explains", r.name),
            format!("The case file says: {t}"),
            measured,
            limit,
            vec![],
            Some("The difference is explained and accepted in the case file; there is nothing to change".to_string()),
        ),
        Status::Missed => (
            "OFFSET-FAULT-MISSED",
            Severity::WillFail,
            format!("{}: the check did not see a seeded fault", r.name),
            format!(
                "A fault was put into a correct offset on purpose and the comparison still agreed, so a real fault of that size would pass. {}",
                lines(r)
            ),
            measured,
            limit,
            suggest(
                "Make the tolerance smaller or the fault larger, and check that the comparison measures what it should",
                "A smaller tolerance gives more false differences",
            ),
            None,
        ),
        Status::Error(e) => (
            "OFFSET-CASE-ERROR",
            Severity::Costly,
            format!("{}: the case could not run", r.name),
            format!("The case stopped with an error: {e}"),
            None,
            None,
            suggest(
                "Fix the case file or the input that the error names",
                "The case checks nothing until it runs",
            ),
            None,
        ),
        Status::Agree | Status::Caught | Status::NotOffset(_) => return None,
    };
    Some(Finding {
        tool: TOOL.into(),
        rule_id: rule_id.into(),
        severity,
        what,
        location: Location {
            detail: Some(r.name.clone()),
            ..Location::default()
        },
        why: Why {
            text,
            measured,
            limit,
            source: source(),
        },
        suggestions,
        no_safe_suggestion: none,
    })
}

/// The findings of all rows.
pub fn findings_of(rows: &[Row], tolerance: f64) -> Vec<Finding> {
    rows.iter().filter_map(|r| finding(r, tolerance)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, status: Status) -> Row {
        Row {
            name: name.into(),
            what: String::new(),
            status,
            worst: 0.5,
            details: (0..5).map(|i| format!("detail {i}")).collect(),
            svg: None,
        }
    }

    #[test]
    fn each_failure_is_a_valid_finding_with_its_own_rule() {
        let cases = [
            (
                row("catalog/2d/a Op", Status::Differ),
                "OFFSET-CATALOG-DIFFER",
            ),
            (row("hard", Status::Differ), "OFFSET-REFERENCES-DISAGREE"),
            (
                row("catalog/2d/a Op", Status::Triaged("why".into())),
                "OFFSET-TRIAGED",
            ),
            (row("fault f", Status::Missed), "OFFSET-FAULT-MISSED"),
            (row("c", Status::Error("boom".into())), "OFFSET-CASE-ERROR"),
        ];
        for (r, id) in cases {
            let f = finding(&r, 0.01).unwrap_or_else(|| panic!("{id}: no finding"));
            assert_eq!(f.rule_id, id);
            f.validate().unwrap();
        }
    }

    #[test]
    fn a_row_that_is_fine_gives_no_finding() {
        for s in [
            Status::Agree,
            Status::Caught,
            Status::NotOffset("drill".into()),
        ] {
            assert!(finding(&row("x", s), 0.01).is_none());
        }
    }

    #[test]
    fn the_numbers_and_the_first_details_are_in_the_finding() {
        let f = finding(&row("catalog/2d/a Op", Status::Differ), 0.01).unwrap();
        assert_eq!(f.why.measured.as_deref(), Some("0.5000 mm"));
        assert_eq!(f.why.limit.as_deref(), Some("0.01 mm"));
        assert!(f.why.text.contains("detail 2") && f.why.text.contains("and 2 more"));
        assert!(!f.why.text.contains("detail 3"));
    }

    #[test]
    fn the_report_round_trips_as_json() {
        let rows = [
            row("c", Status::Error("boom".into())),
            row("ok", Status::Agree),
        ];
        let r = findings::Report::new(findings_of(&rows, 0.01));
        let back = findings::Report::from_json(&r.to_json().unwrap()).unwrap();
        assert_eq!(back.findings.len(), 1);
    }
}
