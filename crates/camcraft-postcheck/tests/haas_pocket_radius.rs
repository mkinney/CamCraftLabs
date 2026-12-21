//! Haas circular-pocket radius presence, from page-checked 96-8210 p. 368 facts; own programs.
use camcraft_postcheck::{Binding, Category, Cite, Report, Severity, check};

fn run(control: &str, body: &str) -> Report {
    let binding = Binding::builtin(control).expect("binding");
    check(body, &binding, None).expect("check")
}

fn words(report: &Report) -> Vec<&camcraft_postcheck::Finding> {
    report
        .findings
        .iter()
        .filter(|f| f.category == Category::Words)
        .collect()
}

#[test]
fn missing_radius_has_its_own_citation() {
    for code in ["G12", "G13"] {
        let report = run("haas-ngc-mill", &format!("{code} Z-1 F100\n"));
        let hits = words(&report);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].message, format!("{code} with no I word"));
        assert_eq!(hits[0].severity, Severity::Warning);
        assert_eq!(hits[0].line, 1);
        match &hits[0].cite {
            Cite::Fact { control, fact } => {
                assert_eq!(control, "haas-ngc-mill");
                assert_eq!(fact.subject, code);
                assert_eq!(fact.predicate, "requires_word");
                assert_eq!(fact.object, "I");
                assert_eq!(fact.page, 368);
                assert_eq!(
                    fact.source,
                    "Haas Mill Operator's Manual, Next Generation Control, 96-8210"
                );
            }
            _ => panic!("expected fact"),
        }
    }
}

#[test]
fn radius_is_required_in_the_current_block() {
    for body in [
        "g012z-1f100 (I5)\n",
        "g013z-1f100 ; I5\n",
        "G12 I2\nG13 Z-1\n",
    ] {
        let report = run("haas-ngc-mill", body);
        assert_eq!(words(&report).len(), 1, "{body}");
    }
    for code in ["G12", "G13"] {
        for radius in ["0", "-1", "0.5", "5"] {
            let report = run("haas-ngc-mill", &format!("{code} I{radius} Z-1 F100\n"));
            assert!(words(&report).is_empty(), "presence only: {code} I{radius}");
        }
    }
}

#[test]
fn expressions_remain_explicitly_unevaluated() {
    for body in ["G12 I#1\n", "G13 Z#2\n"] {
        let report = run("haas-ngc-mill", body);
        assert!(words(&report).is_empty());
        assert!(report.skipped.iter().any(|s| s.line == 1));
    }
}

#[test]
fn other_codes_and_controls_are_unaffected() {
    for control in ["fanuc-0if-mc", "linuxcnc", "tormach-pathpilot"] {
        assert!(words(&run(control, "G12\nG13\n")).is_empty());
    }
    assert!(words(&run("haas-ngc-mill", "G0 X1\nG1 X2 F100\n")).is_empty());
}
