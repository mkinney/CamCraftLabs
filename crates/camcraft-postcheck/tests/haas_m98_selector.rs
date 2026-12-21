//! Haas M98 P presence from the page-checked Haas Mill Programming Workbook, PDF p. 133; own programs.
use camcraft_postcheck::{Binding, Cite, Report, Severity, check};

fn report(control: &str, program: &str) -> Report {
    check(program, &Binding::builtin(control).expect("binding"), None).expect("check")
}

fn missing(control: &str, program: &str) -> Vec<usize> {
    report(control, program)
        .findings
        .iter()
        .filter(|f| f.check == "word-needed" && f.message == "M98 with no P word")
        .map(|f| f.line)
        .collect()
}

#[test]
fn missing_program_selector_has_a_cited_warning() {
    let r = report("haas-ngc-mill", "M98\n");
    let f = r
        .findings
        .iter()
        .find(|f| f.message == "M98 with no P word")
        .expect("warning");
    assert_eq!(f.line, 1);
    assert!(r.skipped.iter().any(|s| s.reason.contains("not followed")));
    assert_eq!(f.severity, Severity::Warning);
    match &f.cite {
        Cite::Fact { fact, .. } => {
            assert_eq!(fact.subject, "M98");
            assert_eq!(fact.predicate, "requires_word");
            assert_eq!(fact.object, "P");
            assert_eq!(fact.source, "Haas Mill Programming Workbook");
            assert_eq!(fact.page, 133);
        }
        other => panic!("expected fact, got {other:?}"),
    }
}

#[test]
fn selector_must_be_in_the_call_block() {
    assert_eq!(
        missing(
            "haas-ngc-mill",
            "G4 P1\nm0098(P100)\nM98 ; P100\nM98 P100\nM98\n"
        ),
        [2, 3, 5]
    );
}

#[test]
fn numeric_presence_does_not_validate_program_numbers() {
    for p in ["100", "0", "-1", "1.5"] {
        assert!(missing("haas-ngc-mill", &format!("m0098p{p}l2\n")).is_empty());
    }
}

#[test]
fn unrelated_codes_and_controls_are_unaffected() {
    assert!(missing("haas-ngc-mill", "M97\nM99\n").is_empty());
    for control in ["linuxcnc", "tormach-pathpilot", "fanuc-0if-mc"] {
        assert!(missing(control, "M98\n").is_empty());
    }
}

#[test]
fn expressions_are_explicitly_skipped() {
    for program in ["M98 P#100\n", "M98 L[1+1]\n"] {
        let r = report("haas-ngc-mill", program);
        assert_eq!(r.skipped.len(), 1);
        assert!(missing("haas-ngc-mill", program).is_empty());
    }
}
