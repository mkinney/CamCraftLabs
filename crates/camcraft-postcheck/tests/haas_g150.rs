//! Haas G150 P presence from stored page-checked Haas 96-8210, PDF p. 433; own test programs.
use camcraft_postcheck::{Binding, Category, Cite, Report, Severity, check};

fn run(control: &str, body: &str) -> Report {
    check(body, &Binding::builtin(control).expect("binding"), None).expect("check")
}

fn hits(report: &Report) -> Vec<usize> {
    report
        .findings
        .iter()
        .filter(|f| f.category == Category::Words && f.message == "G150 with no P word")
        .map(|f| {
            assert_eq!(f.severity, Severity::Warning);
            match &f.cite {
                Cite::Fact { control, fact } => {
                    assert_eq!(control, "haas-ngc-mill");
                    assert_eq!(fact.subject, "G150");
                    assert_eq!(fact.predicate, "requires_word");
                    assert_eq!(fact.object, "P");
                    assert_eq!(fact.page, 433);
                    assert_eq!(
                        fact.source,
                        "Haas Mill Operator's Manual, Next Generation Control, 96-8210"
                    );
                }
                other => panic!("unexpected citation: {other:?}"),
            }
            f.line
        })
        .collect()
}

#[test]
fn warns_with_citation_for_missing_target() {
    assert_eq!(hits(&run("haas-ngc-mill", "G150 X0 Y0 Z-1 Q1")), [1]);
}

#[test]
fn only_the_current_blocks_words_supply_the_target() {
    let body = "P100\nG150 (P100)\ng0150x0;\ng150p100\nG150 ; P100\n";
    assert_eq!(hits(&run("haas-ngc-mill", body)), [2, 3, 5]);
}

#[test]
fn supplied_values_are_presence_only() {
    for value in ["0", "-1", "1.5", "100"] {
        assert!(hits(&run("haas-ngc-mill", &format!("G150 P{value}"))).is_empty());
    }
}

#[test]
fn expressions_other_codes_and_other_controls_do_not_get_this_warning() {
    let report = run("haas-ngc-mill", "G150 P#1\nG150 X[#2]\nG15\nG150.1\n");
    assert!(hits(&report).is_empty());
    assert!(report.skipped.iter().any(|s| s.line == 1));
    assert!(report.skipped.iter().any(|s| s.line == 2));
    for control in ["linuxcnc", "tormach-pathpilot", "fanuc-0if-mc"] {
        assert!(hits(&run(control, "G150")).is_empty());
    }
}
