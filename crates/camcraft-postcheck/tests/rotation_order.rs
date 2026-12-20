//! The order of a G68 rotation with scaling, mirror image and cutter compensation, and the first
//! move after its G69, on FANUC and Haas (CamCraftLabs#663). Our own programs.

use camcraft_postcheck::{Binding, Report, check};

const HEAD: &str = "G21 G17 G90 G94 G40 G49 G80\nG54\nT99 M6\nG43 H99\nG0 X0 Y0 Z5\nF100\n";
/// The line of the first block after [`HEAD`].
const FIRST: usize = 7;
const ON: &str = "G68 X0 Y0 R45";
const SCALE: &str = "G51 X0 Y0 Z0 P2000";
const FANUC: &str = "fanuc-0if-mc";
const HAAS: &str = "haas-ngc-mill";
const CODE: &str = "code-in-rotation";
const BOTH: &str = "rotation-in-scaled-comp";
const MOVE: &str = "absolute-after-rotation";

fn after_head(control: &str, body: &str) -> Report {
    let b = Binding::builtin(control).expect("binding");
    check(&format!("{HEAD}{body}\n"), &b, None).expect("check")
}

/// `(line of the body, check)` of each finding of the rotation checks.
fn found(control: &str, body: &str) -> Vec<(usize, &'static str)> {
    let r = after_head(control, body);
    let hit = r
        .findings
        .iter()
        .filter(|f| [CODE, BOTH, MOVE].contains(&f.check));
    hit.map(|f| (f.line + 1 - FIRST, f.check)).collect()
}

/// The lines of the body that are listed with a reason that has `part`.
fn listed(control: &str, body: &str, part: &str) -> Vec<usize> {
    let r = after_head(control, body);
    let hit = r.skipped.iter().filter(|s| s.reason.contains(part));
    hit.map(|s| s.line + 1 - FIRST).collect()
}

/// The citation of the first finding of `id`.
fn cite(control: &str, body: &str, id: &str) -> String {
    let r = after_head(control, body);
    let f = r.findings.iter().find(|f| f.check == id);
    format!("{}", f.expect("a finding").cite)
}

#[test]
fn scaling_starts_before_the_rotation() {
    let wrong = format!("{ON}\n{SCALE}");
    for (control, page) in [(FANUC, "p. 204"), (HAAS, "p. 260")] {
        assert_eq!(found(control, &wrong), [(2, CODE)], "{control}");
        let c = cite(control, &wrong, CODE);
        assert!(c.contains(page), "{c}");
        let right = format!("{SCALE}\n{ON}\nG1 X5\nG69\nG50");
        assert_eq!(found(control, &right), [], "{control}");
        // After the G69 scaling can start.
        assert_eq!(
            found(control, &format!("{ON}\nG1 X5\nG69\n{SCALE}")),
            [],
            "{control}"
        );
        // A G50 with no scaling on, as a safety line, is not an order fault.
        assert_eq!(found(control, &format!("{ON}\nG50")), [], "{control}");
    }
}

#[test]
fn a_mirror_image_starts_before_the_rotation_on_fanuc() {
    let wrong = format!("{ON}\nG51.1 X0");
    assert_eq!(found(FANUC, &wrong), [(2, CODE)]);
    let c = cite(FANUC, &wrong, CODE);
    assert!(c.contains("p. 161"), "{c}");
    assert_eq!(found(FANUC, &format!("G51.1 X0\n{ON}")), []);
    // Haas writes it as G101, and has no fact for the order.
    assert_eq!(found(HAAS, &format!("{ON}\nG101 X0")), []);
}

#[test]
fn a_rotation_does_not_start_with_scaling_and_compensation_on() {
    let wrong = format!("{SCALE}\nG41 D1 G1 X1 Y1\n{ON}");
    assert_eq!(found(FANUC, &wrong), [(3, BOTH)]);
    let c = cite(FANUC, &wrong, BOTH);
    assert!(c.contains("p. 204"), "{c}");
    assert!(after_head(FANUC, &wrong).fails());
    // Haas has no such fact.
    assert_eq!(found(HAAS, &wrong), []);
    for body in [
        // The order of the manual.
        format!("{SCALE}\n{ON}\nG41 D1 G1 X1 Y1"),
        // Only one of the two is on.
        format!("{SCALE}\n{ON}"),
        format!("G41 D1 G1 X1 Y1\n{ON}"),
        format!("{SCALE}\nG41 D1 G1 X1 Y1\nG40 G1 X0\n{ON}"),
        format!("{SCALE}\nG41 D1 G1 X1 Y1\nG50\n{ON}"),
    ] {
        assert_eq!(found(FANUC, &body), [], "{body}");
        assert!(listed(FANUC, &body, "both are on").is_empty(), "{body}");
    }
}

#[test]
fn scaling_and_compensation_that_are_not_certain_are_listed() {
    for body in [
        // The subprogram can end either.
        format!("{SCALE}\nG41 D1 G1 X1 Y1\nM98 P100\n{ON}"),
        // One of them changes in the block of the G68.
        format!("{SCALE}\nG41 D1 {ON}"),
        format!("{SCALE}\nG41 D1 G1 X1 Y1\nG40 {ON}"),
        // A rotation in space.
        format!("{SCALE}\nG41 D1 G1 X1 Y1\nG68 X0 Y0 Z0 I0 J1 K0 R45"),
    ] {
        let last = body.lines().count();
        assert_eq!(found(FANUC, &body), [], "{body}");
        assert_eq!(listed(FANUC, &body, "both are on"), [last], "{body}");
    }
    // No scaling in the program: a call leaves nothing to list.
    let none = format!("G41 D1 G1 X1 Y1\nM98 P100\n{ON}");
    assert!(listed(FANUC, &none, "both are on").is_empty());
}

#[test]
fn the_first_move_after_a_rotation_is_absolute_on_fanuc() {
    for line in [
        "G91 G0 X5",
        "G91 G1 Y5",
        "G91\nG2 X1 Y1 R1",
        "G91 G81 X1 Z-2 R1",
    ] {
        let body = format!("{ON}\nG1 X5\nG69\n{line}");
        let last = body.lines().count();
        assert_eq!(found(FANUC, &body), [(last, MOVE)], "{line}");
        assert_eq!(found(HAAS, &body), [], "{line}");
    }
    let wrong = format!("{ON}\nG1 X5\nG69\nG91 G0 X5\nX5\nY5");
    // Once, at the first one.
    assert_eq!(found(FANUC, &wrong), [(4, MOVE)]);
    let c = cite(FANUC, &wrong, MOVE);
    assert!(c.contains("p. 201"), "{c}");
    for body in [
        format!("{ON}\nG1 X5\nG69\nG0 X0 Y0\nG91 X5"),
        format!("{ON}\nG1 X5\nG69 G0 X0 Y0\nG91 X5"),
        // The usual end of a tool path.
        format!("{ON}\nG1 X5\nG69\nG91 G28 Z0\nG90 G0 X0 Y0\nG91 X5"),
        // A G69 with no rotation before it, and a new rotation after it.
        "G69\nG91 G0 X5".to_string(),
        format!("{ON}\nG1 X5\nG69\n{ON}\nG91 G1 X5"),
        // No move: a dwell.
        format!("{ON}\nG1 X5\nG69\nG91 G4 X1\nG90 G0 X0"),
    ] {
        assert_eq!(found(FANUC, &body), [], "{body}");
        assert!(listed(FANUC, &body, "after G69").is_empty(), "{body}");
        assert!(listed(FANUC, &body, "the first after").is_empty(), "{body}");
    }
    // A move along the tool axis does not settle it.
    let across = format!("{ON}\nG1 X5\nG69\nG91 G1 Z1\nX5");
    assert_eq!(found(FANUC, &across), [(5, MOVE)]);
    assert_eq!(listed(FANUC, &across, "across the plane"), [4]);
}

#[test]
fn a_full_circle_with_no_end_point_is_a_move_in_the_plane() {
    for (plane, centre, off) in [
        ("G17", "I1 J0", "K1"),
        ("G18", "I1 K0", "J1"),
        ("G19", "J1 K0", "I1"),
        ("G17", "J1", "K1"),
    ] {
        for arc in ["G2", "G3"] {
            let start = format!("{plane}\n{ON}\nG1 X5 Y5 Z5\nG69");
            // Incremental: it is the first move, and it is found once.
            let wrong = format!("{start}\nG91 {arc} {centre}\n{centre}\nG1 X1 Y1 Z1");
            assert_eq!(found(FANUC, &wrong), [(5, MOVE)], "{wrong}");
            assert_eq!(found(HAAS, &wrong), [], "{wrong}");
            // Absolute: it settles the rule.
            let right = format!("{start}\nG90 {arc} {centre}\nG91 G1 X1 Y1 Z1");
            assert_eq!(found(FANUC, &right), [], "{right}");
            assert!(listed(FANUC, &right, "the first after").is_empty());
            // A centre word of another plane, or only R, moves nothing in this one.
            for words in [off, "R1"] {
                let none = format!("{start}\nG90 {arc} {words}\nG91 G1 X1 Y1 Z1");
                assert_eq!(found(FANUC, &none), [(6, MOVE)], "{none}");
            }
        }
    }
    // A helix that names only the tool axis and the centre moves in the plane too.
    let helix = format!("{ON}\nG1 X5\nG69\nG91 G2 Z-1 I1");
    assert_eq!(found(FANUC, &helix), [(4, MOVE)]);
    // In the block of the G69 it is listed.
    let same = format!("{ON}\nG1 X5\nG69 G91 G2 I1");
    assert_eq!(found(FANUC, &same), []);
    assert_eq!(listed(FANUC, &same, "in the block of the G69"), [3]);
    // I with no arc mode is not an arc.
    let line = format!("{ON}\nG1 X5\nG69\nG90 G1 I1\nG91 X1");
    assert_eq!(found(FANUC, &line), [(5, MOVE)]);
}

#[test]
fn a_first_move_that_is_not_certain_is_listed() {
    for (end, part) in [
        ("G69 G91 G0 X5", "in the block of the G69"),
        ("G69\nG91 G28 X0 Y0", "G28, G30 or G53"),
        ("G69\nM98 P100\nG91 G0 X5", "the first after"),
        ("G69\nG90 G0 Z5\nG91 X5", "the first after"),
        ("G69\nG0 X#1\nG91 G0 X5", "the first after"),
        ("M98 P100\nG69\nG91 G0 X5", "the first after"),
    ] {
        let body = format!("{ON}\nG1 X5\n{end}");
        let last = body.lines().count();
        assert_eq!(found(FANUC, &body), [], "{body}");
        assert_eq!(listed(FANUC, &body, part), [last], "{body}");
    }
    // The program sets no G90 or G91 of its own.
    let b = Binding::builtin(FANUC).expect("binding");
    let r = check("G17 G0 X0 Y0\nG68 X0 Y0 R45\nG69\nG0 X5\n", &b, None).expect("check");
    assert!(r.findings.iter().all(|f| f.check != MOVE));
    let hit = r.skipped.iter().find(|s| s.line == 4);
    assert!(hit.is_some_and(|s| s.reason.contains("whether it is absolute")));
}
