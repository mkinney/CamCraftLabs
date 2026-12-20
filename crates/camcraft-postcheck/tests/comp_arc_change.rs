//! Cutter radius compensation on Haas: an arc block that changes the D word or the side (G41, G42)
//! while compensation stays on is refused by a fact of the control; a change that is not certain
//! is listed (CamCraftLabs#663). Our own programs.

use camcraft_postcheck::{Binding, Report, check};

const HEAD: &str =
    "G21 G17 G90 G91.1 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\nS1000 M3\nG0 X0 Y0 Z5\nG1 Z-1 F50\n";
/// The line of the first block after [`HEAD`].
const FIRST: usize = 8;
const HAAS: &str = "haas-ngc-mill";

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

/// A contour on with G41 D1, the body in its second block, and off with a straight move.
fn contour(arc: &str) -> String {
    format!("G41 D1 G1 X10\n{arc}\nG40 G1 X0\n")
}

#[test]
fn a_change_of_d_or_side_in_an_arc_is_refused() {
    for arc in [
        "G3 X20 Y10 I0 J10 D2",
        "G42 G3 X20 Y10 I0 J10",
        "G42 D1 G3 X20 Y10 I0 J10",
    ] {
        let body = contour(arc);
        assert_eq!(found(HAAS, &body), [(2, "comp-change-in-arc")], "{arc}");
        assert_eq!(listed(HAAS, &body), [0; 0], "{arc}");
    }
    // A change of both is two findings.
    let both = contour("G42 D2 G3 X20 Y10 I0 J10");
    assert_eq!(found(HAAS, &both).len(), 2);
    // The fact is cited, and the message names the old and the new value.
    let r = after_head(HAAS, &contour("G2 X20 Y-10 I0 J-10 D3"));
    let f = r.findings.first().expect("a finding");
    assert_eq!(
        f.message,
        "D3 in G2 while D1 is active: a change of D in an arc"
    );
    let cite = format!("{:?}", f.cite);
    assert!(
        cite.contains("changing D value or side during circular block"),
        "{cite}"
    );
    let r = after_head(HAAS, &contour("G42 G3 X20 Y10 I0 J10"));
    let f = r.findings.first().expect("a finding");
    assert_eq!(
        f.message,
        "G42 in G3 while G41 is on: a change of side in an arc"
    );
}

#[test]
fn the_same_d_and_side_again_is_no_change() {
    for arc in [
        "G3 X20 Y10 I0 J10 D1",
        "G3 X20 Y10 I0 J10 D1.0",
        "G41 G3 X20 Y10 I0 J10",
        "G41 D1 G3 X20 Y10 I0 J10",
        "G3 X20 Y10 I0 J10",
    ] {
        let body = contour(arc);
        assert_eq!(found(HAAS, &body), [], "{arc}");
        assert_eq!(listed(HAAS, &body), [0; 0], "{arc}");
    }
}

#[test]
fn a_change_in_a_straight_move_or_with_compensation_off_is_not_this_fault() {
    for body in [
        // The new D and side come with a straight move.
        "G41 D1 G1 X10\nG42 D2 G1 X20\nG40 G1 X0\n",
        // Compensation is off: a D in an arc is no change of an active offset.
        "G1 X10\nG3 X20 Y10 I0 J10 D2\n",
        // An arc mode with no move in the block is no circular block.
        "G41 D1 G1 X10\nG3 X20 Y10 I0 J10\nD2\nG1 Y20\nG40 G1 X0\n",
        // A code that the walk does not follow, in the arc mode, with a D of its own.
        "G41 D1 G1 X10\nG3 X20 Y10 I0 J10\nG12 I5 D2 K1 Q1 Z-1 F20\nG40 G1 X0\n",
        // The X words belong to an offset write, a dwell and a return: none is an arc move.
        "G41 D1 G1 X10\nG3 X20 Y10 I0 J10\nG10 L2 P1 X0 G42\nG40 G1 X0\n",
        "G41 D1 G1 X10\nG3 X20 Y10 I0 J10\nG4 X1 D2\nG40 G1 X0\n",
        "G41 D1 G1 X10\nG3 X20 Y10 I0 J10\nG28 G91 Z0 D2\nG90\nG40 G1 X0\n",
    ] {
        let hits = found(HAAS, body);
        assert!(
            hits.iter().all(|f| f.1 != "comp-change-in-arc"),
            "{body}\n{hits:?}"
        );
    }
}

#[test]
fn a_change_that_is_not_certain_is_listed() {
    for (body, line) in [
        // A D with an expression.
        ("G41 D1 G1 X10\nG3 X20 Y10 I0 J10 D#1\nG40 G1 X0\n", 2),
        // A call may have changed the D: compensation is not known either, so no finding.
        (
            "G41 D1 G1 X10\nM98 P10\nG41 G1 X12\nG3 X20 Y10 I0 J10 D2\nG40 G1 X0\n",
            4,
        ),
        // A macro statement may have set the D.
        ("G41 D1 G1 X10\nD#1\nG3 X20 Y10 I0 J10 D2\nG40 G1 X0\n", 3),
    ] {
        let hits = found(HAAS, body);
        assert!(
            hits.iter().all(|f| f.1 != "comp-change-in-arc"),
            "{body}\n{hits:?}"
        );
        assert!(listed(HAAS, body).contains(&line), "{body}");
    }
}

#[test]
fn other_controls_have_no_such_fact() {
    for control in ["linuxcnc", "tormach-pathpilot", "fanuc-0if-mc"] {
        let hits = found(control, &contour("G3 X20 Y10 I0 J10 D2"));
        assert!(
            hits.iter().all(|f| f.1 != "comp-change-in-arc"),
            "{control} {hits:?}"
        );
    }
}
