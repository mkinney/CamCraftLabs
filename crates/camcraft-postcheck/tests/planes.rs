//! Canned cycles outside G17: the depth and R are on the drilling axis of the active plane where a
//! fact says so, and are listed as not checked where none does (CamCraftLabs#663, a review of its
//! pull request).

use camcraft_postcheck::{Binding, Limits, Report, check};

const HEAD: &str = "G90 G91.1 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\nS1000 M3\nG0 X0 Y0 Z0\n";
/// The controls with a fact that a cycle follows the plane.
const FOLLOW: [&str; 2] = ["linuxcnc", "tormach-pathpilot"];

/// Checks `text` in `plane`, with the state set, the tool at X0 Y0 Z0 and a travel of 5 mm.
fn run(control: &str, plane: &str, text: &str) -> Report {
    let b = Binding::builtin(control).expect("binding");
    let json = r#"{"units":"mm","source":"t","x":[-5,5],"y":[-5,5],"z":[-5,5]}"#;
    let l = Limits::from_json(json).expect("limits");
    check(&format!("G21 {plane} {HEAD}{text}\n"), &b, Some(&l)).expect("check")
}

fn ids(r: &Report) -> Vec<&'static str> {
    r.findings.iter().map(|f| f.check).collect()
}

fn skipped(r: &Report, part: &str) -> bool {
    r.skipped.iter().any(|s| s.reason.contains(part))
}

#[test]
fn the_depth_word_is_that_of_the_drilling_axis() {
    let cases = [
        (
            "G17",
            "G81 X1 Y1 Z-1 R0.1 F100",
            "G81 X1 Y-1 R0.1 F100",
            "no Z",
        ),
        (
            "G18",
            "G81 X1 Z1 Y-1 R0.1 F100",
            "G81 X1 Z-1 R0.1 F100",
            "no Y",
        ),
        (
            "G19",
            "G81 Y1 Z1 X-1 R0.1 F100",
            "G81 Y1 Z-1 R0.1 F100",
            "no X",
        ),
    ];
    for c in FOLLOW {
        for (plane, good, bad, letter) in cases {
            let r = run(c, plane, good);
            assert!(r.findings.is_empty(), "{c} {plane}: {:?}", r.findings);
            assert!(r.skipped.is_empty(), "{c} {plane}");
            let r = run(c, plane, bad);
            assert_eq!(ids(&r), ["cycle-words"], "{c} {plane}");
            assert!(r.findings[0].message.contains(letter), "{c} {plane}");
        }
    }
}

#[test]
fn the_depth_stays_through_a_run_in_its_plane() {
    for c in FOLLOW {
        let r = run(c, "G18", "G81 X1 Z1 Y-1 R0.1 F100\nG81 X2\nX3 Z2");
        assert!(r.findings.is_empty() && r.skipped.is_empty(), "{c}");
    }
}

#[test]
fn r_is_compared_on_the_drilling_axis() {
    for c in FOLLOW {
        for (plane, text) in [
            ("G18", "G81 X1 Z3 Y1 R0.5 F100"),
            ("G19", "G81 Y1 Z3 X1 R0.5 F100"),
        ] {
            let r = run(c, plane, text);
            assert_eq!(ids(&r), ["cycle-r-below-z"], "{c} {plane}");
        }
        // Z is a hole position here: an R below it is correct.
        let r = run(c, "G18", "G81 X1 Z3 Y-1 R0.5 F100");
        assert!(r.findings.is_empty(), "{c}: {:?}", r.findings);
    }
}

#[test]
fn travel_is_checked_on_the_drilling_axis() {
    for c in FOLLOW {
        for (plane, text, start) in [
            ("G18", "G81 X1 Z1 Y-9 R0.1 F100", "Y -9"),
            ("G18", "G81 X1 Z1 Y-1 R9 F100", "Y 9"),
            ("G18", "G81 X1 Z-9 Y-1 R0.1 F100", "Z -9"),
            ("G19", "G81 Y1 Z1 X-9 R0.1 F100", "X -9"),
        ] {
            let r = run(c, plane, text);
            assert_eq!(ids(&r), ["soft-limit"], "{c} {text}");
            let m = &r.findings[0].message;
            assert!(m.starts_with(start), "{c} {text}: {m}");
        }
    }
}

#[test]
fn after_a_cycle_only_the_drilling_axis_is_unknown() {
    let cycle = "G81 X0 Z0 Y-1 R0.1 F100\n";
    let r = run("linuxcnc", "G18", &format!("{cycle}G2 X1 Z1 I1 K0"));
    assert_eq!(r.checked.arc_radii_compared, 1);
    let r = run("linuxcnc", "G18", &format!("{cycle}G17 G2 X1 Y1 I1 J0"));
    assert_eq!(r.checked.arc_radii_compared, 0);
}

#[test]
fn a_change_of_plane_does_not_carry_the_depth_over() {
    let first = "G81 X1 Y1 Z-1 R0.1 F100\n";
    for c in FOLLOW {
        // A different cycle code needs its own depth, and Z is not the depth in G18.
        let r = run(c, "G17", &format!("{first}G18 G83 X2 Z1 R0.1 Q0.1"));
        assert_eq!(ids(&r), ["cycle-words"], "{c}");
        // In one run the kept words belong to the other axis: not judged, and listed.
        let r = run(c, "G17", &format!("{first}G18 G81 X2 Z1"));
        assert!(r.findings.is_empty(), "{c}: {:?}", r.findings);
        assert!(skipped(&r, "change of drilling axis"), "{c}");
    }
}

#[test]
fn a_control_with_no_fact_lists_the_cycle_as_not_checked() {
    for c in ["haas-ngc-mill", "fanuc-0if-mc"] {
        let r = run(c, "G18", "G81 X1 Z-1 R0.1 F100");
        assert!(r.findings.is_empty(), "{c}: {:?}", r.findings);
        assert!(skipped(&r, "no fact for its drilling axis"), "{c}");
        // The axis words are coordinates of the tool, whichever axis it drills along.
        let r = run(c, "G18", "G81 X9 Z-1 R0.1 F100");
        assert_eq!(ids(&r), ["soft-limit"], "{c}");
        let r = run(c, "G17", "G81 X1 Y1 Z-1 R0.1 F100");
        assert!(!skipped(&r, "drilling axis"), "{c}");
    }
}

#[test]
fn a_cycle_in_an_unknown_plane_is_listed() {
    let rest = "G21 G90 G91.1 G54 G94 F100\nG0 X0 Y0 Z0\nG81 X1 Z-1 R0.1\nG17 G2 X1 Y1 I1 J0";
    for c in FOLLOW {
        for lost in ["o<sub> call", "o100 if [#1 EQ 1]\nG18\no100 endif"] {
            let r = run(c, "G17", &format!("{lost}\n{rest}"));
            assert!(r.findings.is_empty(), "{c} {lost}: {:?}", r.findings);
            assert!(skipped(&r, "in an unknown plane"), "{c} {lost}");
            assert_eq!(r.checked.arc_radii_compared, 0, "{c} {lost}");
        }
    }
}
