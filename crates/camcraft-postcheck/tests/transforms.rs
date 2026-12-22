//! Coordinate transforms (rotation, scaling, mirror image, polar coordinates and the like): while
//! one is active its moves are listed and not checked as plain coordinates, and after its cancel
//! they are checked again. Also a cycle code alone in its block (CamCraftLabs#663, reviews of its
//! pull request). Our own programs.

use camcraft_postcheck::{Binding, Limits, Report, check};

const HEAD: &str = "G20 G17 G90 G91.1 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\n";
const ALL: [&str; 4] = [
    "linuxcnc",
    "tormach-pathpilot",
    "haas-ngc-mill",
    "fanuc-0if-mc",
];
/// Each transform with the code that cancels it.
const PAIRS: [(&str, &str); 15] = [
    ("G16", "G15"),
    ("G51 X0 Y0 Z0 P2000", "G50"),
    ("G51.1 X0", "G50.1 X0"),
    ("G51.1 X0 Y0", "G50.1"),
    ("G101 Y0", "G100 Y0"),
    ("G68 X0 Y0 R90", "G69"),
    ("G68 R90", "G69"),
    ("G68.2 X0 Y0 Z0 I0 J30 K0", "G69"),
    ("G268 X0 Y0 Z0 I0 J30 K0", "G269"),
    ("G254", "G255"),
    ("G12.1", "G13.1"),
    ("G7", "G8"),
    ("G43.4 H1", "G49"),
    ("G43.5 H1", "G43 H1"),
    ("G234 H1", "G44 H1"),
];

/// Checks `text` after `HEAD`, with travel limits in inches.
fn run(control: &str, text: &str) -> Report {
    let b = Binding::builtin(control).expect("binding");
    let json = r#"{"units":"in","source":"t","x":[-10,10],"y":[-5,5],"z":[-1,0.5]}"#;
    let l = Limits::from_json(json).expect("limits");
    check(&format!("{HEAD}{text}\n"), &b, Some(&l)).expect("check")
}

fn ids(r: &Report) -> Vec<&'static str> {
    r.findings.iter().map(|f| f.check).collect()
}

/// The reasons listed for the last block of the program.
fn last(r: &Report) -> Vec<&str> {
    let on_last = r.skipped.iter().filter(|s| s.line == r.blocks);
    on_last.map(|s| s.reason.as_str()).collect()
}

const START: &str = "S500 M3\nG0 X0 Y0 Z0.4\n";

#[test]
fn a_move_under_a_transform_is_listed_and_not_checked() {
    for c in ALL {
        for (on, _) in PAIRS {
            for moves in [
                "G1 Z-0.8 F5",
                "G0 X8 Y0",
                "G0 X8 Y0\nG1 X99 F5",
                "G81 X1 Y180 Z-0.5 R0.1 F5",
                "G2 X1 Y99 I5 F5",
                "G1 X1 F5\nM8\nX2 Y99",
            ] {
                let r = run(c, &format!("{START}{on}\n{moves}"));
                assert!(r.findings.is_empty(), "{c} {on} {moves}: {:?}", r.findings);
                let code = on.split(' ').next().unwrap_or(on);
                let want = format!("coordinate transform active ({code})");
                let got = last(&r);
                assert!(
                    got.len() == 1 && got[0].starts_with(&want),
                    "{c} {on} {moves}: {got:?}"
                );
            }
        }
    }
}

#[test]
fn after_its_cancel_a_move_is_checked_again() {
    for c in ALL {
        for (on, off) in PAIRS {
            let r = run(c, &format!("{START}{on}\nG0 X8 Y0\n{off}\nG0 X1 Y99"));
            assert_eq!(ids(&r), ["soft-limit"], "{c} {on}");
            assert!(last(&r).is_empty(), "{c} {on}: {:?}", last(&r));
            // The position from before the cancel is not used.
            let r = run(c, &format!("{START}{on}\n{off}\nG91\nG0 Z0.4"));
            assert!(r.findings.is_empty(), "{c} {on}: {:?}", r.findings);
        }
    }
}

#[test]
fn a_cancel_ends_its_own_transform_only() {
    for (i, (on, _)) in PAIRS.iter().enumerate() {
        for (j, (_, off)) in PAIRS.iter().enumerate() {
            let tip = |s: &str| ["G43.4", "G43.5", "G234"].iter().any(|c| s.starts_with(c));
            let same = |k: usize| {
                let other = PAIRS[k].0;
                (on.starts_with("G68") && other.starts_with("G68")) || (tip(on) && tip(other))
            };
            let mirror = |s: &str| s.starts_with("G51.1") || s.starts_with("G101");
            if i == j || same(j) || (mirror(on) && mirror(PAIRS[j].0)) {
                continue;
            }
            let r = run("haas-ngc-mill", &format!("{START}{on}\n{off}\nG0 X1 Y99"));
            assert!(r.findings.is_empty(), "{on} {off}: {:?}", r.findings);
            assert_eq!(last(&r).len(), 1, "{on} {off}");
        }
    }
}

/// The tool tip stays inside the travel, and the tilted head does not have to: no clean result.
#[test]
fn a_tilted_move_under_tool_centre_point_control_is_listed() {
    for (c, on) in [("fanuc-0if-mc", "G43.4 H1"), ("haas-ngc-mill", "G234 H1")] {
        let text = format!("{START}{on}\nG0 X9 Y4 Z0.4 A30 B-45\nG1 X9.5 F5\nG49\nG0 X1 Y1 Z0.4");
        let r = run(c, &text);
        assert!(r.findings.is_empty(), "{c}: {:?}", r.findings);
        let code = on.split(' ').next().unwrap_or(on);
        let n = r.skipped.iter().filter(|s| s.reason.contains(code));
        assert_eq!(n.count(), 2, "{c}: {:?}", r.skipped);
        assert!(last(&r).is_empty(), "{c}: {:?}", last(&r));
        // M6 does not end it.
        let r = run(c, &format!("{START}{on}\nT2 M6\nG0 X1 Y99"));
        assert!(r.findings.is_empty(), "{c}: {:?}", r.findings);
        assert_eq!(last(&r).len(), 1, "{c}");
    }
}

#[test]
fn a_mirror_is_cancelled_axis_by_axis() {
    for (on, off) in [("G51.1 X0 Y0", "G50.1 X0"), ("G101 X0 Y0", "G100 X0")] {
        let r = run("haas-ngc-mill", &format!("{START}{on}\n{off}\nG0 X1 Y99"));
        assert!(r.findings.is_empty(), "{on}: {:?}", r.findings);
        assert_eq!(last(&r).len(), 1, "{on}");
        let text = format!("{START}{on}\n{off}\n{}\nG0 X1 Y99", off.replace('X', "Y"));
        assert_eq!(ids(&run("haas-ngc-mill", &text)), ["soft-limit"], "{on}");
    }
}

#[test]
fn checks_that_need_no_position_still_run() {
    let r = run("linuxcnc", "G0 X0 Y0 Z0.4\nG68 X0 Y0 R45\nG1 X1 Y1 F5");
    assert_eq!(ids(&r), ["spindle-at-feed"]);
    let r = run("haas-ngc-mill", &format!("{START}G16\nG81 X1 Y45 R0.1 F5"));
    assert_eq!(ids(&r), ["cycle-words"]);
}

#[test]
fn a_cancel_at_the_start_changes_nothing() {
    for off in ["G15", "G50", "G69", "G15 G50 G69"] {
        let r = run("fanuc-0if-mc", &format!("{START}{off}\nG91 G0 Z0.4"));
        assert_eq!(ids(&r), ["soft-limit"], "{off}");
    }
}

#[test]
fn a_transform_that_may_be_active_is_listed() {
    let may = "a coordinate transform may be active";
    let tail = "G90 G20 G17 G54\nG0 X1 Y99";
    for (c, text) in [
        // One branch of a condition starts it.
        ("linuxcnc", "o1 if [#1 EQ 1]\nG68 X0 Y0 R90\no1 endif"),
        // A subprogram can leave the transform of this program on or off.
        ("haas-ngc-mill", "G68 X0 Y0 R90\nM98 P1000"),
        // A G code with an expression can be any code.
        ("haas-ngc-mill", "G#1"),
        // A jump arrives from a place where it is on.
        (
            "fanuc-0if-mc",
            "G68 X0 Y0 R90\nIF [#1 EQ 1] GOTO 9\nG69\nN9 G4 P1",
        ),
    ] {
        let r = run(c, &format!("{START}{text}\n{tail}"));
        assert!(r.findings.is_empty(), "{text}: {:?}", r.findings);
        let listed = r.skipped.iter().any(|s| s.reason.starts_with(may));
        assert!(listed, "{text}: {:?}", r.skipped);
    }
    // With no transform in the program, the moves after a call are checked.
    let r = run("haas-ngc-mill", &format!("{START}M98 P1000\n{tail}"));
    assert_eq!(ids(&r), ["soft-limit"]);
}

#[test]
fn a_transform_with_an_expression_counts() {
    let r = run("linuxcnc", &format!("{START}G68 X0 Y0 R#1\nG0 X1 Y99"));
    assert!(r.findings.is_empty(), "{:?}", r.findings);
    assert_eq!(last(&r).len(), 1);
}

#[test]
fn a_cycle_code_alone_in_its_block_takes_the_motion_mode() {
    for c in ALL {
        for code in ["G76", "G74", "G5", "G5.1 Q1", "G84.2", "G12 I1"] {
            let text = format!("G0 X0 Y0\nG0 Z0.5\n{code}\nX1 Y1 Z-0.5 R0.1 Q0.01 F5\nX2");
            let r = run(c, &text);
            // LinuxCNC refuses a G5 with no words of its own (tests/block_words.rs).
            let other = r.findings.iter().filter(|f| f.check != "block-words");
            assert_eq!(other.count(), 0, "{c} {code}: {:?}", r.findings);
            let n = r.skipped.iter().filter(|s| s.line > r.blocks - 2);
            let n = n.filter(|s| s.reason.contains("no known motion mode"));
            assert_eq!(n.count(), 2, "{c} {code}: {:?}", r.skipped);
        }
    }
}

#[test]
fn a_setting_alone_in_its_block_leaves_the_motion_mode() {
    for code in ["G103 P1", "G187 P1", "G43.1 H1", "G69", "G15"] {
        let r = run("haas-ngc-mill", &format!("{START}{code}\nX1 Y99"));
        assert_eq!(ids(&r), ["soft-limit"], "{code}");
        assert!(r.skipped.is_empty(), "{code}: {:?}", r.skipped);
    }
}
