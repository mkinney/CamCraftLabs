//! Tests of the range type and the Markdown output.

use super::*;
use crate::metrics::{Measure, Report, Unit};
use crate::render::{compare, format_change, format_value, markdown};

#[test]
fn range_overlap_and_contains() {
    let r = Range::new(100, 200).unwrap_or(Range { start: 0, end: 0 });
    assert!(r.contains(100));
    assert!(!r.contains(200));
    assert_eq!(r.overlap(50, 150), 50);
    assert_eq!(r.overlap(150, 250), 50);
    assert_eq!(r.overlap(0, 50), 0);
    assert_eq!(r.overlap(120, 130), 10);
    assert!(Range::new(5, 5).is_err());
    assert!(Range::new(6, 5).is_err());
}

#[test]
fn values_and_changes_in_their_units() {
    assert_eq!(format_value(None, Unit::Hours), "—");
    assert_eq!(format_value(Some(3.0), Unit::Count), "3");
    assert_eq!(format_value(Some(2.25), Unit::Hours), "2.2");
    assert_eq!(format_value(Some(6.04), Unit::Percent), "6.0%");
    assert_eq!(format_change(Some(3.0), Some(5.0), Unit::Count), "+2");
    assert_eq!(format_change(Some(5.0), Some(3.0), Unit::Count), "-2");
    assert_eq!(format_change(Some(1.0), Some(1.0), Unit::Hours), "0.0");
    assert_eq!(format_change(Some(1.02), Some(1.0), Unit::Hours), "0.0");
    assert_eq!(
        format_change(Some(10.0), Some(12.5), Unit::Percent),
        "+2.5 pp"
    );
    assert_eq!(format_change(None, Some(1.0), Unit::Count), "—");
}

fn report(range: Range, values: &[(&'static str, &str, Option<f64>)]) -> Report {
    Report {
        repo: "o/r".to_string(),
        range,
        measures: values
            .iter()
            .map(|(s, n, v)| Measure {
                section: s,
                name: n.to_string(),
                value: *v,
                unit: Unit::Count,
            })
            .collect(),
        notes: vec!["a note".to_string()],
    }
}

#[test]
fn markdown_has_one_table_per_section() {
    let r = report(
        Range {
            start: 0,
            end: 86_400,
        },
        &[
            ("S1", "x", Some(1.0)),
            ("S2", "y", None),
            ("S1", "z", Some(2.0)),
        ],
    );
    let md = markdown(&r, 86_400 * 2);
    assert!(md.starts_with("# Flow telemetry: o/r, 1970-01-01 → 1970-01-02\n"));
    assert!(md.contains("on 1970-01-03."));
    assert!(md.contains("## S1\n\n| Measure | Value |\n|---|---:|\n| x | 1 |\n| z | 2 |\n"));
    assert!(md.contains("## S2\n\n| Measure | Value |\n|---|---:|\n| y | — |\n"));
    assert!(md.contains("## Notes\n\n- a note\n"));
    assert!(md.contains("never by name"));
}

#[test]
fn compare_lines_up_rows_and_keeps_rows_of_one_side() {
    let a = report(
        Range {
            start: 0,
            end: 86_400,
        },
        &[("S", "x", Some(1.0)), ("S", "only a", Some(4.0))],
    );
    let b = report(
        Range {
            start: 86_400,
            end: 2 * 86_400,
        },
        &[("S", "x", Some(3.0)), ("S", "only b", Some(5.0))],
    );
    let md = compare(&a, &b, 3 * 86_400);
    assert!(md.contains(
        "| Measure | A: 1970-01-01 → 1970-01-02 | B: 1970-01-02 → 1970-01-03 | Change (B − A) |"
    ));
    assert!(md.contains("| x | 1 | 3 | +2 |\n"));
    assert!(md.contains("| only a | 4 | 0 | -4 |\n"));
    assert!(md.contains("| only b | 0 | 5 | +5 |\n"));
    assert!(md.contains("- A: a note\n- B: a note\n"));
}
