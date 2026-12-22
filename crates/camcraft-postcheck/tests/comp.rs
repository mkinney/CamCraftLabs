//! Cutter radius compensation: each fault is a cited finding where the control has a fact and a
//! "not checked" line where it has none, and a correct contour is clean (CamCraftLabs#663). Our own
//! programs.

use camcraft_postcheck::{Binding, Category, Report, Severity, binding::BUILTIN, check};

const HEAD: &str =
    "G21 G17 G90 G91.1 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\nS1000 M3\nG0 X0 Y0 Z5\nG1 Z-1 F50\n";
/// The line of the first block after [`HEAD`].
const FIRST: usize = 8;
const LINUXCNC: &str = "linuxcnc";
const PATHPILOT: &str = "tormach-pathpilot";
const HAAS: &str = "haas-ngc-mill";
const FANUC: &str = "fanuc-0if-mc";

fn after_head(control: &str, body: &str) -> Report {
    let b = Binding::builtin(control).expect("binding");
    check(&format!("{HEAD}{body}"), &b, None).expect("check")
}

/// `(line of the body, check)` of each finding.
fn found(control: &str, body: &str) -> Vec<(usize, &'static str)> {
    let r = after_head(control, body);
    let hit = r.findings.iter();
    hit.map(|f| (f.line + 1 - FIRST, f.check)).collect()
}

/// The lines of the body that are listed as not checked.
fn listed(control: &str, body: &str) -> Vec<usize> {
    let r = after_head(control, body);
    r.skipped.iter().map(|s| s.line + 1 - FIRST).collect()
}

#[track_caller]
fn clean(control: &str, body: &str) {
    assert_eq!(found(control, body), [], "{control}\n{body}");
    assert_eq!(listed(control, body), [0; 0], "{control}\n{body}");
}

#[test]
fn a_correct_contour_is_clean() {
    for body in [
        // The switch in the block of its straight move.
        "G41 D1 G1 X10 F50\nG3 X20 Y10 I0 J10\nG1 Y20\nG40 G1 X0\nG0 Z5\nG28 Z5\nG55\nG0 X0 Y0\nM5\nM30\n",
        // The switch alone, its move in the next block.
        "G1 X1\nG42 D1\nG1 X10\nG2 X20 Y-10 I0 J-10\nG1 Y-20\nG40\nG0 X0\nG2 X2 Y-20 I1 J0\nM30\n",
        // G40 with nothing to cancel, before an arc.
        "G40\nG2 X2 Y0 I1 J0\nM30\n",
        // Turned on and off with no move between.
        "G41 D1\nG40\nG2 X2 Y0 I1 J0\nM30\n",
        // On again for the next pass.
        "G41 D1 G1 X10\nG40 G1 X0\nG41 D1 G1 X10\nG40 G1 X0\nM30\n",
    ] {
        for control in BUILTIN {
            clean(control, body);
        }
    }
}

#[test]
fn on_while_it_is_on() {
    for code in ["G41 D1", "G42 D1", "G41.1 D3", "G42.1 D3"] {
        let body = format!("G41 D1 G1 X10\n{code} G1 X20\nG40 G1 X0\n");
        for control in [LINUXCNC, PATHPILOT] {
            assert_eq!(found(control, &body), [(2, "comp-already-on")], "{control}");
        }
        // Haas has no such fact.
        assert_eq!(found(HAAS, &body), []);
    }
}

#[test]
fn an_arc_as_the_lead_in() {
    for body in ["G41 D1\nG2 X2 Y0 I1 J0\n", "G1 X0\nG41 D1 G2 X2 Y0 I1 J0\n"] {
        assert_eq!(found(HAAS, body), [(2, "comp-arc")], "{body}");
        let r = after_head(PATHPILOT, body);
        assert_eq!(r.findings.len(), 1, "{body}");
        assert_eq!(r.findings[0].severity, Severity::Warning, "a guideline");
        // No fact on LinuxCNC: listed.
        assert_eq!(found(LINUXCNC, body), []);
        assert_eq!(listed(LINUXCNC, body), [2]);
    }
    assert_eq!(found(FANUC, "G41 D1\nG2 X2 Y0 I1 J0\n"), [(2, "comp-arc")]);
}

#[test]
fn an_arc_as_the_lead_out() {
    let body = "G41 D1 G1 X10\nG1 X20\nG40\nG2 X22 Y0 I1 J0\n";
    for control in BUILTIN {
        assert_eq!(found(control, body), [(4, "comp-arc")], "{control}");
        assert!(after_head(control, body).fails(), "{control}");
    }
    let body = "G41 D1 G1 X10\nG40 G2 X12 Y0 I1 J0\n";
    for control in [LINUXCNC, PATHPILOT, HAAS] {
        assert_eq!(found(control, body), [(2, "comp-arc")], "{control}");
    }
    // One fault, one finding: the alarm for the arc mode.
    assert_eq!(found(FANUC, body), [(2, "comp-in-arc-mode")]);
}

#[test]
fn a_switch_in_the_arc_mode() {
    let body = "G41 D1 G1 X10\nG2 X12 Y0 I1 J0\nG40\nG1 X0\n";
    assert_eq!(found(FANUC, body), [(3, "comp-in-arc-mode")]);
    for control in [LINUXCNC, PATHPILOT, HAAS] {
        clean(control, body);
    }
    let body = "G2 X2 Y0 I1 J0\nG42 D1\nG1 X10\nG40 G1 X0\n";
    assert_eq!(found(FANUC, body), [(2, "comp-in-arc-mode")]);
    // The G1 of the block is the motion mode at the switch.
    clean(FANUC, "G2 X2 Y0 I1 J0\nG42 D1 G1 X10\nG40 G1 X0\n");
    // Nothing to cancel.
    clean(FANUC, "G2 X2 Y0 I1 J0\nG40\nG1 X0\n");
    assert_eq!(listed(FANUC, "M98 P10\nG41 D1\n"), [1, 2]);
}

#[test]
fn on_again_in_the_arc_mode() {
    // Already on: the two FANUC manuals do not agree, so it is listed.
    for again in ["G41 D1", "G41 D2", "G42 D1"] {
        let alone = format!("G41 D1 G1 X10\nG3 X20 Y10 I0 J10\n{again}\nG1 Y20\nG40 G1 X0\n");
        assert_eq!(found(FANUC, &alone), [], "{again}");
        assert_eq!(listed(FANUC, &alone), [3], "{again}");
        let moving = format!("G41 D1 G1 X10\n{again} G3 X20 Y10 I0 J10\nG40 G1 X0\n");
        assert_eq!(found(FANUC, &moving), [], "{again}");
        assert_eq!(listed(FANUC, &moving), [2], "{again}");
        // Haas has a fact for a change of side or D in an arc: tests/comp_arc_change.rs.
    }
    // After a call it is not known whether it was on.
    let call = "M98 P10\nG2 X2 Y0 I1 J0\nG41 D1\nG1 X10\n";
    let hits = found(FANUC, call);
    assert!(hits.iter().all(|f| f.1 != "comp-in-arc-mode"), "{hits:?}");
    assert!(listed(FANUC, call).contains(&3));
    // Cancelled before: a start, and an error.
    let start = "G41 D1 G1 X10\nG40 G1 X0\nG2 X2 Y0 I1 J0\nG41 D1\nG1 X10\n";
    assert_eq!(found(FANUC, start), [(4, "comp-in-arc-mode")]);
}

#[test]
fn normal_direction_control_is_not_compensation() {
    // On FANUC, G40.1 to G42.1 are normal direction control (modal group 18).
    for code in ["G41.1", "G42.1"] {
        for body in [
            format!("{code}\nG2 X2 Y0 I1 J0\nG40.1\nM30\n"),
            format!("{code} G1 X5\nG40.1\nG18\nM30\n"),
            format!("{code}\nG18\nM30\n"),
        ] {
            assert_eq!(found(FANUC, &body), [], "{body}");
        }
        // It does not change that G41 is on, and its block is listed when it has axis words.
        let both = format!("G41 D1 G1 X10\n{code}\nG40.1\nG18\n");
        assert_eq!(found(FANUC, &both), [(4, "plane-under-comp")]);
        assert_eq!(listed(FANUC, &format!("{code} G1 X5\n")), [1]);
        // Haas has no fact for these codes.
        assert_eq!(found(HAAS, &format!("{code} G1 X5\nM30\n")), []);
    }
}

#[test]
fn the_program_ends_with_compensation_on() {
    for end in ["M2", "M30"] {
        let body = format!("G41 D1 G1 X10\n{end}\n");
        let r = after_head(FANUC, &body);
        assert_eq!(found(FANUC, &body), [(2, "code-under-comp")]);
        assert_eq!(r.findings[0].severity, Severity::Warning, "no alarm");
    }
}

#[test]
fn a_move_that_may_not_carry_out_the_switch() {
    // Whether a move along Z carries out the G40 is not known.
    let body = "G41 D1 G1 X10\nG40\nG0 Z5\nG2 X12 Y0 I1 J0\n";
    for control in BUILTIN {
        assert_eq!(found(control, body), [], "{control}");
        assert_eq!(listed(control, body), [4], "{control}");
        let safe = "G41 D1 G1 X10\nG40\nG0 Z5\nG0 X0\nG2 X2 Y0 I1 J0\n";
        clean(control, safe);
        // Z is in the plane of G18.
        let g18 = "G18\nG41 D1 G1 X10\nG40\nG0 Z5\nG2 X12 Z5 I1 K0\n";
        assert_eq!(listed(control, g18), [0; 0], "{control}");
        // After a call it is not known whether the G40 cancels anything.
        let call = "M98 P10\nG21 G17 G90 G54 G40\nG1 Z0 F50\nG2 X2 Y0 I1 J0\n";
        assert!(found(control, call).iter().all(|f| f.1 != "comp-arc"));
        assert!(listed(control, call).contains(&4), "{control}");
    }
}

#[test]
fn planes() {
    let body = "G19\nG41 D1 G1 Y10\nG40 G1 Y0\n";
    assert_eq!(found(LINUXCNC, body), [(2, "comp-plane")]);
    assert_eq!(found(HAAS, body), [(2, "comp-plane")]);
    clean(LINUXCNC, "G18\nG41 D1 G1 X10\nG40 G1 X0\n");
    assert_eq!(listed(HAAS, "M98 P10\nG41 D1 G1 X10\n"), [1, 2]);

    let change = "G41 D1 G1 X10\nG18\nG40 G1 X0\n";
    assert_eq!(found(FANUC, change), [(2, "plane-under-comp")]);
    assert_eq!(found(HAAS, change), [(2, "comp-plane")]);
    for control in [LINUXCNC, PATHPILOT] {
        assert_eq!(found(control, change), [], "{control}");
        assert_eq!(listed(control, change), [2], "{control}");
    }
    // The same plane again is no change, but the codes are refused as such by one of two facts.
    let same = "G41 D1 G1 X10\nG17\nG40 G1 X0\n";
    assert_eq!(found(FANUC, same), []);
    assert_eq!(listed(FANUC, same), [2]);
    // Off before the change, in the same block.
    for control in BUILTIN {
        clean(control, "G41 D1 G1 X10\nG1 X20\nG40 G1 X0\nG18\nG17\n");
    }
}

#[test]
fn codes_that_need_it_off() {
    for (controls, code) in [
        (&[LINUXCNC, PATHPILOT][..], "G55"),
        (&[LINUXCNC, PATHPILOT], "G59.3"),
        (&[LINUXCNC, PATHPILOT], "G28 Z5"),
        (&[LINUXCNC, PATHPILOT], "G30 Z5"),
        (&[PATHPILOT], "G54.1 P3"),
        (&[LINUXCNC], "G38.2 Z-5 F50"),
        (&[HAAS], "G103 P1"),
        (&[HAAS], "G31 X20 F50"),
        (&[HAAS], "M0"),
        (&[HAAS], "G35 X1 Y1 Z-1 F50"),
        (&[HAAS], "G36 X1 Y1 Z-1 F50"),
        (&[HAAS], "G136 X1 Y1 Z-1 F50"),
        (&[HAAS], "M96 P20 Q30"),
        (&[PATHPILOT, FANUC], "G47 X1 Y1"),
        (&[FANUC], "G45 X20"),
        (&[FANUC], "G46 X20"),
        (&[FANUC], "G48 X20"),
        (&[HAAS, FANUC], "M30"),
    ] {
        let body = format!("G41 D1 G1 X10\n{code}\n");
        for control in BUILTIN {
            let want = if controls.contains(&control) {
                vec![(2, "code-under-comp")]
            } else {
                vec![]
            };
            assert_eq!(found(control, &body), want, "{control} {code}");
            let off = found(control, &format!("G41 D1 G1 X10\nG40 G1 X0\n{code}\n"));
            assert_eq!(off, [], "{control} {code}");
        }
    }
}

#[test]
fn a_tool_table_change_is_refused_under_compensation() {
    for l in ["L1", "L10", "L11", "L1.0"] {
        let body = format!("G41 D1 G1 X10\nG10 {l} P1 R0.5\n");
        for control in BUILTIN {
            let want = if [LINUXCNC, PATHPILOT].contains(&control) {
                vec![(2, "code-under-comp")]
            } else {
                vec![]
            };
            assert_eq!(found(control, &body), want, "{control} {l}");
            clean(
                control,
                &format!("G41 D1 G1 X10\nG40 G1 X0\nG10 {l} P1 R0.5\n"),
            );
        }
    }
    let r = after_head(LINUXCNC, "G41 D1 G1 X10\nG10 L10 P1 Z0\n");
    let f = r.findings.first().expect("a finding");
    assert_eq!(f.message, "G10 L10 while cutter radius compensation is on");
    // G10 L2 and L20 set a work offset, which these facts do not refuse.
    for l in ["L2 P1", "L20 P1"] {
        let body = format!("G41 D1 G1 X10\nG10 {l} X0\n");
        let got = found(LINUXCNC, &body);
        assert!(got.iter().all(|f| f.1 != "code-under-comp"), "{l} {got:?}");
    }
    // An L word that is not a number is listed, not guessed.
    let body = "G41 D1 G1 X10\nG10 L#1 P1 R0.5\n";
    assert_eq!(found(LINUXCNC, body), []);
    assert!(listed(LINUXCNC, body).contains(&2));
}

#[test]
fn dynamic_compensation_needs_its_diameter() {
    let body = "G41.1 G1 X10\nG40 G1 X0\n";
    assert_eq!(found(LINUXCNC, body), [(1, "comp-words")]);
    clean(LINUXCNC, "G41.1 D6 G1 X10\nG40 G1 X0\n");
    // G41 with no D takes the tool in the spindle.
    clean(LINUXCNC, "G41 G1 X10\nG40 G1 X0\n");
}

#[test]
fn a_line_that_is_not_evaluated_makes_no_finding() {
    // A G1 to a parameter is the lead-out; a branch may have turned the compensation off.
    for body in [
        "G41 D1 G1 X10\nG40\nG1 X#1\nG2 X#2 Y0 I1 J0\n",
        "G41 D1 G1 X10\no1 if [#1 EQ 1]\nG40 G1 X0\no1 endif\nG41 D1 G1 X10\nG55\nG40 G1 X0\n",
    ] {
        let got = found(LINUXCNC, body);
        let comp = |f: &&(usize, &str)| f.1 == "comp-arc" || f.1 == "comp-already-on";
        assert_eq!(got.iter().filter(comp).count(), 0, "{got:?}");
    }
    // After the G41 the state is known again.
    let body = "M98 P10\nG41 D1 G1 X10\nG55\n";
    assert_eq!(found(LINUXCNC, body), [(3, "code-under-comp")]);
}

#[test]
fn every_control_covers_the_category() {
    for control in BUILTIN {
        let r = after_head(control, "");
        assert!(r.not_covered().all(|c| c != Category::CutterComp));
    }
}
