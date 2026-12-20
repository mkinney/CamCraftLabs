//! Codes that FANUC or Haas refuses while a G68 rotation is active: a reference return, a change
//! of the coordinate system and a change of plane (CamCraftLabs#663). Our own programs.

use camcraft_postcheck::{Binding, Category, Report, check};

const HEAD: &str = "G21 G17 G90 G94 G40 G49 G80\nG54\nT99 M6\nG43 H99\nG0 X0 Y0 Z5\nF100\n";
/// The line of the first block after [`HEAD`].
const FIRST: usize = 7;
const ON: &str = "G68 X0 Y0 R45";
const FANUC: &str = "fanuc-0if-mc";
const HAAS: &str = "haas-ngc-mill";
const CODE: &str = "code-in-rotation";
const PLANE: &str = "plane-in-rotation";

fn after_head(control: &str, body: &str) -> Report {
    let b = Binding::builtin(control).expect("binding");
    check(&format!("{HEAD}{body}\n"), &b, None).expect("check")
}

/// `(line of the body, check)` of each finding of the new checks.
fn found(control: &str, body: &str) -> Vec<(usize, &'static str)> {
    let r = after_head(control, body);
    let hit = r
        .findings
        .iter()
        .filter(|f| [CODE, PLANE].contains(&f.check));
    hit.map(|f| (f.line + 1 - FIRST, f.check)).collect()
}

/// The lines of the body that are listed with a reason that has `part`.
fn listed(control: &str, body: &str, part: &str) -> Vec<usize> {
    let r = after_head(control, body);
    let hit = r.skipped.iter().filter(|s| s.reason.contains(part));
    hit.map(|s| s.line + 1 - FIRST).collect()
}

#[test]
fn a_reference_return_in_a_rotation_is_refused_on_fanuc() {
    for line in ["G91 G28 Z0", "G27 X0 Y0", "G29 X0", "G91 G30 Z0"] {
        let body = format!("{ON}\nG1 X5\n{line}");
        assert_eq!(found(FANUC, &body), [(3, CODE)], "{line}");
        // The facts of Haas do not refuse it.
        assert_eq!(found(HAAS, &body), [], "{line}");
    }
    let r = after_head(FANUC, &format!("{ON}\nG91 G28 Z0"));
    let f = r.findings.iter().find(|f| f.check == CODE);
    let f = f.expect("a finding");
    assert_eq!(f.message, "G28 while the G68 rotation is active: no G69");
    assert!(format!("{}", f.cite).contains("p. 201"), "{}", f.cite);
    assert!(r.fails());
}

#[test]
fn a_change_of_the_coordinate_system_in_a_rotation_is_refused_on_fanuc() {
    for line in [
        "G52 X1 Y1",
        "G53 G0 Z0",
        "G54",
        "G55",
        "G59",
        "G54.1 P3",
        "G92 X0 Y0",
        "G92 X0 S3000",
    ] {
        let body = format!("{ON}\n{line}");
        assert_eq!(found(FANUC, &body), [(2, CODE)], "{line}");
        assert_eq!(found(HAAS, &body), [], "{line}");
    }
    // The limit of the spindle speed is not a coordinate system.
    assert_eq!(found(FANUC, &format!("{ON}\nG92 S3000")), []);
}

#[test]
fn a_rotation_that_has_ended_refuses_nothing() {
    for line in ["G91 G28 Z0", "G55", "G18"] {
        for end in [format!("G69\n{line}"), format!("G69 {line}")] {
            for control in [FANUC, HAAS] {
                let body = format!("{ON}\nG1 X5\n{end}");
                assert_eq!(found(control, &body), [], "{control}: {body}");
                assert!(listed(control, &body, "G68 rotation").is_empty(), "{body}");
            }
        }
        // No rotation in the program: nothing is found and nothing is listed for it.
        for body in [line.to_string(), format!("M98 P100\n{line}")] {
            assert_eq!(found(FANUC, &body), [], "{body}");
            assert!(listed(FANUC, &body, "rotation").is_empty(), "{body}");
        }
    }
}

#[test]
fn a_change_of_plane_in_a_rotation_is_refused_on_fanuc_and_haas() {
    for (control, page) in [(FANUC, "p. 200"), (HAAS, "p. 400")] {
        let body = format!("{ON}\nG18\nG17");
        assert_eq!(found(control, &body), [(2, PLANE), (3, PLANE)], "{control}");
        let r = after_head(control, &body);
        let f = r.findings.iter().find(|f| f.check == PLANE);
        let f = f.expect("a finding");
        assert_eq!(
            f.message,
            "change of plane to G18 while the G68 rotation is active"
        );
        assert!(format!("{}", f.cite).contains(page), "{}", f.cite);
        // The plane of the rotation itself comes before it, in its block or earlier.
        for body in ["G18 G68 X0 Z0 R45\nG1 X5", "G18\nG68 X0 Z0 R45\nG1 X5"] {
            assert_eq!(found(control, body), [], "{control}: {body}");
            assert!(listed(control, body, "change of plane").is_empty());
        }
        // The same plane again is no change, and the facts do not say whether it is refused.
        let same = format!("{ON}\nG17");
        assert_eq!(found(control, &same), [], "{control}");
        assert_eq!(listed(control, &same, "change of plane"), [2], "{control}");
    }
}

#[test]
fn a_rotation_that_is_not_certain_is_listed() {
    let part = "not known whether a G68 rotation in the plane is active";
    for body in [
        // The subprogram can end the rotation.
        format!("{ON}\nM98 P100\nG55"),
        format!("{ON}\nIF [#1 EQ 1] GOTO 9\nG69\nN9 G55"),
        // With I, J and K, G68 turns the part in space.
        "G68 X0 Y0 Z0 I0 J1 K0 R45\nG55".to_string(),
    ] {
        let last = body.lines().count();
        assert_eq!(found(FANUC, &body), [], "{body}");
        assert_eq!(listed(FANUC, &body, part), [last], "{body}");
    }
    // A G68 in the plane after one in space is certain again.
    let again = format!("G68 X0 Y0 Z0 I0 J1 K0 R45\nG69\n{ON}\nG55");
    assert_eq!(found(FANUC, &again), [(4, CODE)]);
    // The order of the two in one block is not in the facts.
    let one = "G55 G68 X0 Y0 R45";
    assert_eq!(found(FANUC, one), []);
    assert_eq!(listed(FANUC, one, "block that starts the G68"), [1]);
    // The tilted plane is another function with rules of its own.
    let tilted = "G68.2 X0 Y0 Z0 I0 J30 K0\nG55";
    assert_eq!(found(FANUC, tilted), []);
    assert!(listed(FANUC, tilted, "G68 rotation").is_empty());
}

#[test]
fn rotation_is_covered_on_fanuc_and_haas_only() {
    for (control, covered) in [
        (FANUC, true),
        (HAAS, true),
        ("linuxcnc", false),
        ("tormach-pathpilot", false),
    ] {
        let r = after_head(control, "G0 X1");
        let open = r.not_covered().any(|c| c == Category::Rotation);
        assert_eq!(open, !covered, "{control}");
        let body = format!("{ON}\nG18\nG55");
        assert_eq!(found(control, &body).is_empty(), !covered, "{control}");
    }
}
