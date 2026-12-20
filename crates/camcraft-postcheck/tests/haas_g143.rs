//! G143 H-word presence, from stored Haas 96-8210 p. 431 facts; our own test programs.
use camcraft_postcheck::{Binding, Category, Cite, Report, Severity, check};

fn run(control: &str, body: &str) -> Report {
    let binding = Binding::builtin(control).expect("binding");
    check(body, &binding, None).expect("check")
}

fn warnings(report: &Report) -> Vec<&camcraft_postcheck::Finding> {
    report
        .findings
        .iter()
        .filter(|f| f.category == Category::Words && f.message == "G143 with no H word")
        .collect()
}

#[test]
fn missing_h_warns_with_the_exact_fact() {
    for body in ["G143", "g0143 z1", "G143 (H2)", "G143 ; H2"] {
        let r = run("haas-ngc-mill", body);
        let hits = warnings(&r);
        assert_eq!(hits.len(), 1, "{body}");
        let hit = hits[0];
        assert_eq!(hit.line, 1);
        assert_eq!(hit.check, "word-needed");
        assert_eq!(hit.severity, Severity::Warning);
        match &hit.cite {
            Cite::Fact { control, fact } => {
                assert_eq!(control, "haas-ngc-mill");
                assert_eq!(fact.subject, "G143");
                assert_eq!(fact.predicate, "requires_word");
                assert_eq!(fact.object, "H");
                assert_eq!(fact.page, 431);
                assert_eq!(
                    fact.source,
                    "Haas Mill Operator's Manual, Next Generation Control, 96-8210"
                );
            }
            other => panic!("unexpected citation: {other:?}"),
        }
    }
}

#[test]
fn same_block_presence_only() {
    for body in ["G143H1", "h0g143", "G143 H-1", "G143 H1.5"] {
        assert!(warnings(&run("haas-ngc-mill", body)).is_empty(), "{body}");
    }
    let r = run("haas-ngc-mill", "H1\nG143");
    assert_eq!(warnings(&r).len(), 1);
    assert_eq!(warnings(&r)[0].line, 2);
}

#[test]
fn other_controls_and_codes_do_not_get_this_warning() {
    for control in ["linuxcnc", "tormach-pathpilot", "fanuc-0if-mc"] {
        assert!(warnings(&run(control, "G143")).is_empty());
    }
    assert!(warnings(&run("haas-ngc-mill", "G43 H1\nG144")).is_empty());
}

#[test]
fn expression_blocks_remain_explicitly_unevaluated() {
    for body in ["G143 H#1", "G143 Z[#1+1]"] {
        let r = run("haas-ngc-mill", body);
        assert!(warnings(&r).is_empty());
        assert!(r.skipped.iter().any(|s| s.line == 1), "{body}");
    }
}
