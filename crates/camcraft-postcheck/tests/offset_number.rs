//! The P word of G10 L2 and G10 L20 on LinuxCNC and PathPilot: missing, not an integer, or out of
//! the range of coordinate systems that the control's fact gives is refused (CamCraftLabs#663). Our
//! own programs.

use camcraft_postcheck::{Binding, Category, Report, check};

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

/// `(line of the body, check)` of each finding.
fn found(control: &str, body: &str) -> Vec<(usize, &'static str)> {
    let r = after_head(control, body);
    r.findings
        .iter()
        .map(|f| (f.line + 1 - FIRST, f.check))
        .collect()
}

#[test]
fn a_p_in_the_range_is_clean() {
    for control in [LINUXCNC, PATHPILOT, HAAS, FANUC] {
        for body in [
            "G10 L2 P0 X0 Y0",
            "G10 L2 P1 X1 Y2 Z3",
            "G10 L2 P9 Z-1",
            "G10 L20 P1 X0 Y0",
            "G10 L20 P9.0 Z0",
            "P3 L20 G10 X0",
        ] {
            assert_eq!(found(control, body), [], "{control} {body}");
        }
    }
    // On PathPilot G10 L2 takes a P up to 500; its L20 does not.
    assert_eq!(found(PATHPILOT, "G10 L2 P500 X0"), []);
}

#[test]
fn a_missing_fractional_or_outside_p_is_refused() {
    for (control, body) in [
        (LINUXCNC, "G10 L2 X0 Y0"),
        (LINUXCNC, "G10 L2 P10 X0"),
        (LINUXCNC, "G10 L2 P-1 X0"),
        (LINUXCNC, "G10 L2 P1.5 X0"),
        (LINUXCNC, "G10 L20 P12 X0"),
        (LINUXCNC, "G10 L20 X0"),
        (PATHPILOT, "G10 L2 P501 X0"),
        (PATHPILOT, "G10 L2 X0"),
        (PATHPILOT, "G10 L20 P10 X0"),
        (PATHPILOT, "G10 L20 P2.5 X0"),
    ] {
        assert_eq!(
            found(control, body),
            [(1, "offset-number")],
            "{control} {body}"
        );
    }
}

#[test]
fn the_finding_cites_the_fact_of_its_l() {
    let r = after_head(LINUXCNC, "G10 L20 P12 X0");
    let f = &r.findings[0];
    assert_eq!(
        f.message,
        "G10 L20 P12: the coordinate system is not an integer from 0 to 9"
    );
    assert_eq!(f.category, Category::SetupState);
    assert!(
        f.cite.to_string().contains("G10 L20 alarm_if"),
        "{}",
        f.cite
    );
    assert!(f.cite.to_string().contains("p. 944"), "{}", f.cite);
    let r = after_head(PATHPILOT, "G10 L2 X0");
    assert_eq!(
        r.findings[0].message,
        "G10 L2 with no P word: the coordinate system must be an integer from 0 to 500"
    );
    assert!(r.findings[0].cite.to_string().contains("p. 8"));
}

#[test]
fn other_g10_forms_and_other_controls_are_not_this_check() {
    // L1, L10 and L11 set the tool table: their P is a tool number.
    for body in ["G10 L1 P20 R0.5", "G10 L10 P20 Z0", "G10 L11 P20 Z0"] {
        assert_eq!(found(LINUXCNC, body), [], "{body}");
    }
    // Haas and FANUC have no fact that refuses a P here: a P20 of L20 is G129 on Haas.
    for control in [HAAS, FANUC] {
        assert_eq!(found(control, "G10 L20 P20 X0"), [], "{control}");
        assert_eq!(found(control, "G10 L2 P12 X0"), [], "{control}");
    }
}

#[test]
fn a_p_or_l_that_is_not_a_number_is_listed_not_refused() {
    for body in ["G10 L2 P#1 X0", "G10 L#1 P12 X0", "G10 L2 P[1+11] X0"] {
        let r = after_head(LINUXCNC, body);
        assert!(r.findings.is_empty(), "{body}: {:?}", r.findings);
        assert!(
            r.skipped.iter().any(|s| s.line == FIRST),
            "{body}: {:?}",
            r.skipped
        );
    }
}
