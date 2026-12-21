//! PathPilot M19 word presence, from stored page-checked Post Processor Guidelines p. 7.
use camcraft_postcheck::{Binding, Cite, Report, Severity, check};

fn report(body: &str) -> Report {
    check(
        body,
        &Binding::builtin("tormach-pathpilot").expect("binding"),
        None,
    )
    .expect("check")
}

#[test]
fn both_words_are_required_in_the_same_block_with_their_own_citation() {
    for (body, missing) in [
        ("M19", vec!["R", "Q"]),
        ("M19 R90", vec!["Q"]),
        ("M19 Q5", vec!["R"]),
        ("R90 Q5\nM19 (R90) ; Q5", vec!["R", "Q"]),
        ("m019r90", vec!["Q"]),
    ] {
        let r = report(body);
        let hits: Vec<_> = r
            .findings
            .iter()
            .filter(|f| f.check == "word-needed")
            .collect();
        assert_eq!(hits.len(), missing.len(), "{body}");
        for (hit, letter) in hits.iter().zip(missing) {
            assert_eq!(hit.message, format!("M19 with no {letter} word"));
            assert_eq!(hit.severity, Severity::Warning);
            let Cite::Fact { control, fact } = &hit.cite else {
                panic!("fact citation")
            };
            assert_eq!(control, "tormach-pathpilot");
            assert_eq!(fact.page, 7);
            assert_eq!(fact.object, letter);
            assert_eq!(
                fact.source,
                "Tormach Knowledge Base: PathPilot Post Processor Guidelines"
            );
        }
    }
}

#[test]
fn supplied_words_and_unrelated_blocks_do_not_warn() {
    for body in ["M19 R0 Q0", "m19r90q5", "M190", "(M19)", "R90 Q5"] {
        assert!(
            report(body)
                .findings
                .iter()
                .all(|f| f.check != "word-needed"),
            "{body}"
        );
    }
}

#[test]
fn expressions_are_explicitly_skipped() {
    for body in ["M19 R#1 Q5", "M19 R90 Q[1+2]"] {
        let r = report(body);
        assert!(r.findings.iter().all(|f| f.check != "word-needed"));
        assert!(r.skipped.iter().any(|s| s.line == 1));
    }
}

#[test]
fn other_controls_have_no_new_binding() {
    for control in ["haas-ngc-mill", "fanuc-0if-mc"] {
        let r = check("M19", &Binding::builtin(control).expect("binding"), None).expect("check");
        assert!(r.findings.iter().all(|f| f.check != "word-needed"));
    }
}
