//! G167 Q presence from the stored Haas 96-8210 fact, PDF p. 446; our own programs.
use camcraft_postcheck::{Binding, Severity, check};

fn report(control: &str, program: &str) -> camcraft_postcheck::Report {
    check(program, &Binding::builtin(control).expect("binding"), None).expect("check")
}

fn lines(control: &str, program: &str) -> Vec<usize> {
    report(control, program)
        .findings
        .iter()
        .filter(|f| f.message == "G167 with no Q word")
        .map(|f| f.line)
        .collect()
}

#[test]
fn missing_value_has_the_control_citation() {
    let r = report("haas-ngc-mill", "G167 P100\n");
    let f = r
        .findings
        .iter()
        .find(|f| f.message == "G167 with no Q word")
        .expect("warning");
    assert_eq!(f.severity, Severity::Warning);
    let citation = f.cite.to_string();
    assert!(citation.contains("haas-ngc-mill"));
    assert!(citation.contains("446"));
    assert!(citation.contains("96-8210"));
}

#[test]
fn same_block_presence_ignores_comments_and_previous_values() {
    assert_eq!(
        lines(
            "haas-ngc-mill",
            "Q1\nG167 P100 (Q2)\ng0167p100; Q3\nG167 P100 Q0\n"
        ),
        [2, 3]
    );
    for q in ["0", "-1", "1.25"] {
        assert!(lines("haas-ngc-mill", &format!("G167 P100 Q{q}\n")).is_empty());
    }
}

#[test]
fn other_controls_and_codes_are_unaffected() {
    for control in ["linuxcnc", "tormach-pathpilot", "fanuc-0if-mc"] {
        assert!(lines(control, "G167 P100\n").is_empty());
    }
    assert!(lines("haas-ngc-mill", "G166 P100\n").is_empty());
}

#[test]
fn expressions_are_explicitly_skipped() {
    for program in ["G167 P#1\n", "G167 P100 Q[#1]\n"] {
        let r = report("haas-ngc-mill", program);
        assert!(lines("haas-ngc-mill", program).is_empty());
        assert!(r.skipped.iter().any(|s| s.line == 1));
    }
}
