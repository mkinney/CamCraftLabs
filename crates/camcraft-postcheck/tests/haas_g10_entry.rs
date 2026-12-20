//! Haas G10 entry-word presence from the checked-in 96-8210 fact, PDF p. 367; own programs.

use camcraft_postcheck::{Binding, Cite, Severity, check};

fn findings(control: &str, body: &str) -> Vec<camcraft_postcheck::Finding> {
    let binding = Binding::builtin(control).expect("binding");
    check(body, &binding, None)
        .expect("check")
        .findings
        .into_iter()
        .filter(|f| f.check == "word-needed" && f.message == "G10 with no P word")
        .collect()
}

#[test]
fn omitted_entry_is_a_cited_warning_in_its_own_block() {
    for body in ["G10 L2 X0", "g010 l2 x0 (P1)", "P1\nG10 L2 X0"] {
        let hits = findings("haas-ngc-mill", body);
        assert_eq!(hits.len(), 1, "{body}");
        assert_eq!(hits[0].severity, Severity::Warning);
        assert_eq!(hits[0].line, body.lines().count());
        let Cite::Fact { control, fact } = &hits[0].cite else {
            panic!("expected a control fact");
        };
        assert_eq!(control, "haas-ngc-mill");
        assert_eq!(fact.subject, "G10");
        assert_eq!(fact.predicate, "requires_word");
        assert_eq!(fact.object, "P");
        assert_eq!(fact.page, 367);
        assert_eq!(
            fact.source,
            "Haas Mill Operator's Manual, Next Generation Control, 96-8210"
        );
    }
}

#[test]
fn presence_does_not_validate_entry_number_or_offset_selector() {
    for body in ["G10 L2 P1 X0", "G10 L2 P0", "G10 L2 P-1", "G10 P1.5"] {
        assert!(findings("haas-ngc-mill", body).is_empty(), "{body}");
    }
    for body in ["G1 X0", "(G10 L2)", "G100 L2"] {
        assert!(findings("haas-ngc-mill", body).is_empty(), "{body}");
    }
    for control in ["linuxcnc", "tormach-pathpilot", "fanuc-0if-mc"] {
        assert!(findings(control, "G10 L2 X0").is_empty(), "{control}");
    }
}
