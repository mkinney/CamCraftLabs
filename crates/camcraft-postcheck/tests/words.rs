//! Dwell, tool length, spindle speed and tool words: a word that its code needs, and a value that
//! the control refuses, each by a fact of the control (CamCraftLabs#663). Our own programs.

use camcraft_postcheck::{Binding, Category, Report, Severity, binding::BUILTIN, check};

const HEAD: &str = "G21 G17 G90 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\nS1000 M3\nG0 X0 Y0 Z5\n";
/// The line of the first block after [`HEAD`].
const FIRST: usize = 7;
const LINUXCNC: &str = "linuxcnc";
const PATHPILOT: &str = "tormach-pathpilot";
const HAAS: &str = "haas-ngc-mill";
const FANUC: &str = "fanuc-0if-mc";

fn after_head(control: &str, body: &str) -> Report {
    let b = Binding::builtin(control).expect("binding");
    check(&format!("{HEAD}{body}\n"), &b, None).expect("check")
}

/// `(line of the body, severity, message)` of each finding of the word rules.
fn found(control: &str, body: &str) -> Vec<(usize, Severity, String)> {
    let r = after_head(control, body);
    let hit = r.findings.iter().filter(|f| f.category == Category::Words);
    hit.map(|f| (f.line + 1 - FIRST, f.severity, f.message.clone()))
        .collect()
}

fn one(severity: Severity, message: &str) -> Vec<(usize, Severity, String)> {
    vec![(1, severity, message.into())]
}

#[test]
fn good_words_give_no_finding() {
    for control in BUILTIN {
        for body in [
            "G4 P0.5",
            "G04 P0",
            "G43 H2",
            "G43 Z10 H0",
            "S0",
            "S500 M4",
            "T0",
        ] {
            assert_eq!(found(control, body), [], "{control} {body}");
        }
    }
    assert_eq!(found(FANUC, "G04 X1.5"), []);
    // LinuxCNC and PathPilot take the tool in the spindle when G43 has no H.
    for control in [LINUXCNC, PATHPILOT] {
        assert_eq!(found(control, "G43"), [], "{control}");
    }
    assert_eq!(found(PATHPILOT, "T1000"), []);
    assert_eq!(found(LINUXCNC, "T1001"), []);
}

#[test]
fn a_dwell_with_no_time() {
    for control in [LINUXCNC, PATHPILOT] {
        let want = one(Severity::Error, "G4 with no P word");
        assert_eq!(found(control, "G4"), want, "{control}");
        assert_eq!(found(control, "G4 X1"), want, "{control}");
    }
    // Haas can keep a P from an earlier block, and no FANUC fact names an alarm: warnings.
    let want = one(Severity::Warning, "G4 with no P word");
    assert_eq!(found(HAAS, "G04"), want);
    let want = one(Severity::Warning, "G4 with no P or X word");
    assert_eq!(found(FANUC, "G04"), want);
}

#[test]
fn a_negative_dwell() {
    for control in [LINUXCNC, PATHPILOT] {
        let want = one(Severity::Error, "G4 P-1 is below 0");
        assert_eq!(found(control, "G4 P-1"), want, "{control}");
    }
    for control in [HAAS, FANUC] {
        assert_eq!(found(control, "G4 P-1"), [], "{control}: no fact");
    }
}

#[test]
fn the_h_of_a_length_offset() {
    for control in [LINUXCNC, PATHPILOT] {
        let want = one(Severity::Error, "G43 H-1 is below 0");
        assert_eq!(found(control, "G43 H-1"), want, "{control}");
        let want = one(Severity::Error, "G43 H1.5 is not a whole number");
        assert_eq!(found(control, "G43 Z10 H1.5"), want, "{control}");
    }
    let want = one(Severity::Warning, "G43 with no H word");
    assert_eq!(found(HAAS, "G43 Z10"), want);
    let want = one(Severity::Warning, "G44 with no H word");
    assert_eq!(found(HAAS, "G44 Z10"), want);
    assert_eq!(found(FANUC, "G43 Z10"), [], "no fact that is a rule");
}

#[test]
fn spindle_speed_and_tool_number() {
    for control in [LINUXCNC, PATHPILOT] {
        let want = one(Severity::Error, "S-500 is below 0");
        assert_eq!(found(control, "S-500 M3"), want, "{control}");
        let want = one(Severity::Error, "T-2 is below 0");
        assert_eq!(found(control, "T-2"), want, "{control}");
        let want = one(Severity::Error, "G96 with no S word");
        assert_eq!(found(control, "G96"), want, "{control}");
        assert_eq!(found(control, "G96 S100"), [], "{control}");
    }
    let want = one(Severity::Error, "T1001 is above 1000");
    assert_eq!(found(PATHPILOT, "T1001"), want);
}

#[test]
fn a_block_with_an_expression_is_listed() {
    for body in ["S#1 M3", "G4 P[#1+1]", "T#2 M6", "G43 H#3"] {
        assert_eq!(found(LINUXCNC, body), [], "{body}");
        let r = after_head(LINUXCNC, body);
        assert!(r.skipped.iter().any(|s| s.line == FIRST), "{body}");
    }
}

#[test]
fn the_words_of_a_call_are_its_arguments() {
    assert_eq!(found(HAAS, "G65 P9000 S-1 T-1"), []);
    assert_eq!(found(LINUXCNC, "M98 P100 S-1"), []);
}

#[test]
fn each_control_covers_the_category() {
    for control in BUILTIN {
        let r = after_head(control, "");
        assert!(r.not_covered().all(|c| c != Category::Words), "{control}");
    }
}

#[test]
fn haas_extended_offset_needs_its_own_selector() {
    let want = one(Severity::Warning, "G154 with no P word");
    for body in ["G154", "g154", "G154 X0", "G154 (P1)", "G154 ; P1"] {
        assert_eq!(found(HAAS, body), want, "{body}");
    }
    for body in ["G154 P1", "G154 P99", "g154p1", "G154.1"] {
        assert_eq!(found(HAAS, body), [], "{body}");
    }
    assert_eq!(
        found(HAAS, "G4 P1\nG154"),
        vec![(2, Severity::Warning, "G154 with no P word".into())]
    );
    for control in [LINUXCNC, PATHPILOT, FANUC] {
        assert_eq!(found(control, "G154"), [], "{control}");
    }
    let report = after_head(HAAS, "G154");
    let hit = report
        .findings
        .iter()
        .find(|f| f.message == "G154 with no P word")
        .expect("missing-selector warning");
    assert!(hit.cite.to_string().contains("441"));
    let report = after_head(HAAS, "G154 P#1");
    assert!(report.skipped.iter().any(|s| s.line == FIRST));
    assert_eq!(found(HAAS, "G154 P#1"), []);
}

#[test]
fn haas_g10_needs_its_own_l_word() {
    let want = one(Severity::Warning, "G10 with no L word");
    for body in ["G10 P1 X0", "G010 P1 X0 (L2)", "G10 L2 P1 X0\nG10 P1 X0"] {
        let hits = found(HAAS, body);
        assert_eq!(hits.len(), 1, "{body}");
        assert_eq!(hits[0].1, want[0].1);
        assert_eq!(hits[0].2, want[0].2);
        assert_eq!(hits[0].0, if body.contains('\n') { 2 } else { 1 });
    }
    for body in ["G10 L2 P1 X0", "G10 L20 P1 X0", "G10 L0 P1", "G1 X0"] {
        assert_eq!(found(HAAS, body), [], "{body}");
    }
    for control in [LINUXCNC, PATHPILOT, FANUC] {
        assert_eq!(found(control, "G10 P1 X0"), [], "{control}");
    }
}
