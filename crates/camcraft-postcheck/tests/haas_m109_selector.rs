//! Haas M109 P presence from the page-checked 96-8210 fact, PDF p. 489; our own programs.
use camcraft_postcheck::{Binding, Report, Severity, check};

fn report(control: &str, program: &str) -> Report {
    check(program, &Binding::builtin(control).expect("binding"), None).expect("check")
}

fn missing(control: &str, program: &str) -> Vec<usize> {
    report(control, program)
        .findings
        .iter()
        .filter(|f| f.check == "word-needed" && f.message == "M109 with no P word")
        .map(|f| f.line)
        .collect()
}

#[test]
fn missing_selector_has_a_cited_warning() {
    let r = report(
        "haas-ngc-mill",
        "M109
",
    );
    let f = r
        .findings
        .iter()
        .find(|f| f.message == "M109 with no P word")
        .expect("warning");
    assert_eq!(f.line, 1);
    assert_eq!(f.severity, Severity::Warning);
    let cite = format!("{:?}", f.cite);
    assert!(cite.contains("489"), "{cite}");
    assert!(cite.contains("requires_word"), "{cite}");
}

#[test]
fn current_block_selector_is_required_including_alternate_spelling() {
    assert_eq!(
        missing(
            "haas-ngc-mill",
            "G4 P1
m0109 (P500)
M109 ; P500
"
        ),
        [2, 3]
    );
    assert_eq!(
        missing(
            "haas-ngc-mill",
            "M109 P500
M109
"
        ),
        [2]
    );
}

#[test]
fn supplied_values_are_presence_only() {
    for p in ["500", "10500", "0", "-1", "500.5"] {
        assert!(
            missing(
                "haas-ngc-mill",
                &format!(
                    "M109 P{p}
"
                )
            )
            .is_empty()
        );
    }
}

#[test]
fn other_codes_and_controls_do_not_get_this_check() {
    assert!(
        missing(
            "haas-ngc-mill",
            "M108
M110
"
        )
        .is_empty()
    );
    for control in ["linuxcnc", "tormach-pathpilot", "fanuc-0if-mc"] {
        assert!(
            missing(
                control, "M109
"
            )
            .is_empty()
        );
    }
}
