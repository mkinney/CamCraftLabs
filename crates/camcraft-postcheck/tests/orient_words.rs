//! M19 word-presence checks from the checked-in LinuxCNC Documentation fact, PDF p. 980.
use camcraft_postcheck::{Binding, Severity, check};

fn findings(control: &str, body: &str) -> Vec<camcraft_postcheck::Finding> {
    let binding = Binding::builtin(control).expect("binding");
    check(body, &binding, None)
        .expect("check")
        .findings
        .into_iter()
        .filter(|f| f.check == "word-needed" && f.message.starts_with("M19"))
        .collect()
}

#[test]
fn missing_orientation_words_are_cited_warnings() {
    let hits = findings("linuxcnc", "M19\n");
    assert_eq!(hits.len(), 2);
    for hit in hits {
        assert_eq!(hit.severity, Severity::Warning);
        let camcraft_postcheck::Cite::Fact { fact, .. } = hit.cite else {
            panic!("expected a fact citation");
        };
        assert_eq!(fact.page, 980);
        assert_eq!(fact.subject, "M19");
    }
}

#[test]
fn each_word_is_required_in_the_current_block() {
    for (body, missing) in [
        ("M19 R0", "Q"),
        ("M19 Q0", "R"),
        ("R0 Q1\nm019 (R0 Q1)", "R"),
    ] {
        let hits = findings("linuxcnc", body);
        assert!(
            hits.iter()
                .any(|h| h.message == format!("M19 with no {missing} word"))
        );
    }
}

#[test]
fn supplied_values_and_other_controls_are_unaffected() {
    for body in ["M19 R0 Q0", "m019 r90 q2", "M19 R-1 Q0.5 P1"] {
        assert!(findings("linuxcnc", body).is_empty());
    }
    for control in ["haas-ngc-mill", "tormach-pathpilot", "fanuc-0if-mc"] {
        assert!(findings(control, "M19").is_empty());
    }
}
