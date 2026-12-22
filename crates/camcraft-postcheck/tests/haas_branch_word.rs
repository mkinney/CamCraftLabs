//! Haas M96 target presence from the stored Haas Mill Programming Workbook p. 131 fact;
//! our own regression programs (CamCraftLabs#663).
use camcraft_postcheck::{Binding, Category, Report, Severity, check};

fn report(control: &str, program: &str) -> Report {
    check(program, &Binding::builtin(control).expect("binding"), None).expect("check")
}

fn hits(r: &Report) -> Vec<usize> {
    r.findings
        .iter()
        .filter(|f| f.category == Category::Words && f.message == "M96 with no P word")
        .map(|f| f.line)
        .collect()
}

#[test]
fn missing_target_warns_with_its_source() {
    let r = report("haas-ngc-mill", "M96 Q1\n");
    assert_eq!(hits(&r), [1]);
    let f = r
        .findings
        .iter()
        .find(|f| f.message == "M96 with no P word")
        .expect("warning");
    assert_eq!(f.severity, Severity::Warning);
    let cite = f.cite.to_string();
    assert!(cite.contains("Haas Mill Programming Workbook"), "{cite}");
    assert!(cite.contains("131"), "{cite}");
}

#[test]
fn target_must_be_in_the_same_block_and_outside_comments() {
    for input in [
        "M96",
        "M096 Q1",
        "/M96",
        "N10 m96q1",
        "M96 (P10)",
        "M96 ; P10",
    ] {
        assert_eq!(hits(&report("haas-ngc-mill", input)), [1], "{input}");
    }
    assert_eq!(hits(&report("haas-ngc-mill", "P10\nM96 Q1\n")), [2]);
}

#[test]
fn presence_only_and_control_isolation() {
    for input in ["M96 P10 Q1", "m096p0q1", "M96 P-1", "M96 P1.5", "M960"] {
        assert!(hits(&report("haas-ngc-mill", input)).is_empty(), "{input}");
    }
    for control in ["linuxcnc", "tormach-pathpilot", "fanuc-0if-mc"] {
        assert!(hits(&report(control, "M96 Q1")).is_empty(), "{control}");
    }
}

#[test]
fn expressions_are_not_evaluated() {
    for input in ["M96 P#1 Q1", "M96 P[1+2] Q1", "M96 Q#1"] {
        let r = report("haas-ngc-mill", input);
        assert!(hits(&r).is_empty());
        assert!(r.skipped.iter().any(|s| s.line == 1), "{input}");
    }
}
