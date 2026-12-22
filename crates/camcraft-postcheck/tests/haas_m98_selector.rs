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

/// The stored NGC mill manual facts (96-8210, PDF p. 486) name the path as the alternative to P.
#[test]
fn a_program_path_after_the_call_is_a_selector() {
    for block in [
        "M98 (USB0/O00100)",
        "m098(USB0/My Parts/O00100.nc) L2",
        "N10 (call) M98 (USB0/O00100) ; note",
    ] {
        let r = report("haas-ngc-mill", block);
        assert!(missing("haas-ngc-mill", block).is_empty(), "{block}");
        // the call itself is still listed as not followed
        assert!(
            r.skipped.iter().any(|s| s.reason.contains("not followed")),
            "{block}"
        );
    }
}

#[test]
fn other_parentheses_are_not_a_selector() {
    for block in [
        "M98 (call the pocket program)",
        "M98 (O00100)",
        "M98 (/O00100)",
        "M98 (USB0/o00100)",
        "M98 (USB0/O100)",
        "M98 (USB0/O00100 pocket)",
        "M98 ;(USB0/O00100)",
        "(USB0/O00100) M98",
        "M98 (pocket) (USB0/O00100)",
        "M98 L2 (USB0/O00100)",
    ] {
        assert_eq!(missing("haas-ngc-mill", block), [1], "{block}");
    }
    // a path that is never closed makes the whole block unread, and the report lists it
    assert_eq!(
        report("haas-ngc-mill", "M98 (USB0/O00100\n").skipped.len(),
        1
    );
    // a path selects a program for M98 only
    let r = report("haas-ngc-mill", "G4 (USB0/O00100)\n");
    assert!(r.findings.iter().any(|f| f.check == "word-needed"));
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
/// Disjoint scanning must retain adjacency and comment boundaries on large blocks.
#[test]
fn comment_heavy_calls_keep_path_selection_local() {
    let comments = "(a)".repeat(16_000);
    assert_eq!(
        missing("haas-ngc-mill", &format!("M98 {comments}\n")).len(),
        1
    );
    assert_eq!(
        missing("haas-ngc-mill", &format!("M98 {comments}(USB0/O00100)\n")).len(),
        1
    );
    assert!(missing("haas-ngc-mill", &format!("{comments} M98 (USB0/O00100)\n")).is_empty());
    assert_eq!(missing("haas-ngc-mill", "M98 ;(USB0/O00100)\n").len(), 1);
}
