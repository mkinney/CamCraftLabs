//! Haas G89 dwell presence from page-checked 96-8210 p. 418; original regression programs.
use camcraft_postcheck::{Binding, Cite, Report, Severity, check};

const HEAD: &str = "G21 G17 G90 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\nS1000 M3\nG0 X0 Y0 Z5\n";

fn run(control: &str, body: &str) -> Report {
    let binding = Binding::builtin(control).expect("binding");
    check(&format!("{HEAD}{body}"), &binding, None).expect("check")
}

#[test]
fn missing_dwell_has_its_own_citation() {
    for code in ["G89", "g089"] {
        let report = run("haas-ngc-mill", &format!("{code} X1 Z-2 R1 F100 (P1)\n"));
        assert_eq!(report.findings.len(), 1, "{report:?}");
        let finding = &report.findings[0];
        assert_eq!(finding.line, 7);
        assert_eq!(finding.check, "cycle-words");
        assert_eq!(finding.severity, Severity::Warning);
        assert_eq!(finding.message, "G89 with no P given in this cycle run");
        let Cite::Fact { control, fact } = &finding.cite else {
            panic!("missing fact");
        };
        assert_eq!(control, "haas-ngc-mill");
        assert_eq!(fact.subject, "G89");
        assert_eq!(fact.predicate, "requires_word");
        assert_eq!(fact.object, "P");
        assert_eq!(fact.page, 418);
    }
}

#[test]
fn supplied_and_retained_dwell_satisfy_presence() {
    for body in [
        "G89 X1 Z-2 R1 P0 F100\nX2\nG89 X3\n",
        "G89 X1 Z-2 R1 P0.5 F100\n",
        "G82 X1 Z-2 R1 P0.5 F100\nG89 X2 Z-2 R1\n",
    ] {
        let report = run("haas-ngc-mill", body);
        assert!(report.findings.is_empty(), "{body}: {report:?}");
    }
}

#[test]
fn cancelled_dwell_does_not_supply_a_new_cycle() {
    let report = run(
        "haas-ngc-mill",
        "G89 X1 Z-2 R1 P1 F100\nG80\nG89 X2 Z-2 R1\n",
    );
    assert_eq!(report.findings.len(), 1, "{report:?}");
    assert_eq!(report.findings[0].line, 9);
    assert!(report.findings[0].message.contains("no P"));
}

#[test]
fn other_cycles_do_not_acquire_the_requirement() {
    let report = run("haas-ngc-mill", "G81 X1 Z-2 R1 F100\n");
    assert!(report.findings.is_empty(), "{report:?}");
}

#[test]
fn binding_is_specific_to_haas() {
    for control in ["linuxcnc", "tormach-pathpilot", "fanuc-0if-mc"] {
        let report = run(control, "G89 X1 Z-2 R1 F100\n");
        assert!(
            report.findings.iter().all(|f| !f.message.contains("no P")),
            "{report:?}"
        );
    }
}
