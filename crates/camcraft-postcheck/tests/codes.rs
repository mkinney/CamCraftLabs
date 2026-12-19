//! G codes that are not a plain move: spindle-synchronized moves (G33, G33.1), the length offset
//! with axis words (G43.1), and codes that the walk does not follow. None may be read as a move of
//! the mode before it (CamCraftLabs#663, a review of its pull request).

use camcraft_postcheck::{Binding, Limits, Report, Severity, check};

/// No spindle start, and G80 is the active motion mode.
const HEAD: &str = "G20 G17 G90 G91.1 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\n";
const ALL: [&str; 4] = [
    "linuxcnc",
    "tormach-pathpilot",
    "haas-ngc-mill",
    "fanuc-0if-mc",
];
/// The controls derived from RS-274/NGC.
const NGC: [&str; 2] = ["linuxcnc", "tormach-pathpilot"];

/// Checks `text` after `HEAD`, with a Z travel of -1 to 0.5 in.
fn run(control: &str, text: &str) -> Report {
    let b = Binding::builtin(control).expect("binding");
    let json = r#"{"units":"in","source":"t","z":[-1,0.5]}"#;
    let l = Limits::from_json(json).expect("limits");
    check(&format!("{HEAD}{text}\n"), &b, Some(&l)).expect("check")
}

fn ids(r: &Report) -> Vec<&'static str> {
    r.findings.iter().map(|f| f.check).collect()
}

fn listed(r: &Report, part: &str) -> bool {
    r.skipped.iter().any(|s| s.reason.contains(part))
}

#[test]
fn a_rigid_tap_needs_the_spindle() {
    for code in ["G33.1", "G33"] {
        let text = format!("G0 X0 Y0\nG0 Z0.5\n{code} Z-0.5 K0.05");
        let r = run("linuxcnc", &text);
        assert_eq!(ids(&r), ["spindle-for-cycle"], "{code}");
        assert!(r.fails(), "{code}");
        assert!(r.findings[0].message.starts_with(code), "{code}");
        assert_eq!(r.checked.feed_moves, 1, "{code}");
        // The mill facts of PathPilot do not say that it stops: the own rule warns.
        let r = run("tormach-pathpilot", &text);
        assert_eq!(ids(&r), ["spindle-at-feed"], "{code}");
        assert_eq!(r.findings[0].severity, Severity::Warning, "{code}");
    }
}

#[test]
fn a_rigid_tap_after_a_cycle_is_correct() {
    let text = "S500 M3\nG0 X0 Y0\nG0 Z0.5\nG81 X0 Y0 Z-0.5 R0.1 F5\nG80\nG33.1 Z-0.5 K0.05";
    for c in NGC {
        let r = run(c, text);
        assert!(r.findings.is_empty(), "{c}: {:?}", r.findings);
        assert!(r.skipped.is_empty(), "{c}: {:?}", r.skipped);
    }
}

#[test]
fn a_synchronized_move_needs_no_feed_but_a_length_offset() {
    let r = run("tormach-pathpilot", "T2 M6\nS500 M3\nG33.1 Z-0.5 K0.05");
    assert_eq!(ids(&r), ["length-after-change"]);
}

#[test]
fn a_rigid_tap_does_not_stay_at_its_end_point() {
    // The end point is checked, and an incremental move after the tap starts from no known Z.
    let start = "S500 M3\nG0 X0 Y0 Z0.5\n";
    let r = run("linuxcnc", &format!("{start}G33.1 Z-2 K0.05"));
    assert_eq!(ids(&r), ["soft-limit"]);
    let tail = "G91\nG0 Z-0.6";
    let r = run("linuxcnc", &format!("{start}G33.1 Z-0.5 K0.05\n{tail}"));
    assert!(r.findings.is_empty(), "{:?}", r.findings);
    // A thread (G33) does stay there.
    let r = run("linuxcnc", &format!("{start}G33 Z-0.5 K0.05\n{tail}"));
    assert_eq!(ids(&r), ["soft-limit"]);
}

#[test]
fn the_axis_words_of_a_length_offset_are_not_a_move() {
    for c in NGC {
        for text in ["G43.1 Z1.5", "G0 X0 Y0\nG43.1 Z5"] {
            let r = run(c, text);
            assert!(r.findings.is_empty(), "{c} {text}: {:?}", r.findings);
            // PathPilot has no fact for these words, so there the block is listed.
            assert_eq!(listed(&r, "G43.1"), c != "linuxcnc", "{c} {text}");
        }
    }
    // A move in the same block is refused by the control: not passed without a word.
    let r = run("linuxcnc", "S500 M3\nG1 G43.1 X1 Z1 F5");
    assert!(listed(&r, "G43.1"));
}

#[test]
fn an_unknown_code_is_not_read_as_the_mode_before_it() {
    for c in ALL {
        for code in [
            "G5 X1 Y1 I0 J1 P0 Q-1",
            "G5.1 X1 Y1 I1 J0",
            "G76 X1 Y1 Z-5 R0.1 Q0.1 P1 F5",
            "G74 X1 Y1 Z-5 R0.1 F5",
            "G68 X0 Y0 R45",
            "G12 I0.5 F5",
        ] {
            for mode in ["", "G0 X0 Y0 Z0\n", "G2 X0 Y0 I1 J0 F5\n"] {
                let r = run(c, &format!("S500 M3\n{mode}{code}\nX3 Y3 Z9"));
                let line = r.blocks;
                let early = r.findings.iter().find(|f| f.line >= line - 1);
                assert!(early.is_none(), "{c} {mode}{code}: {early:?}");
                let name = code.split(' ').next().unwrap_or(code);
                assert!(listed(&r, &format!("{name} with")), "{c} {mode}{code}");
                assert!(listed(&r, "no known motion mode"), "{c} {mode}{code}");
            }
        }
    }
}

#[test]
fn a_kept_cycle_word_after_an_unknown_code_is_not_missing() {
    // FANUC keeps the Q of G76 for the G83 after it.
    let text = "S500 M3\nG76 X1 Y1 Z-0.5 R0.1 Q0.1 P1 F5\nG83 X2";
    let r = run("fanuc-0if-mc", text);
    assert!(r.findings.is_empty(), "{:?}", r.findings);
}

#[test]
fn an_unknown_code_with_an_expression_leaves_the_mode_unknown() {
    let r = run("linuxcnc", "S500 M3\nG0 X0 Y0\nG5 X#1 Y1 I0 J1\nX1 Z9");
    assert!(r.findings.is_empty(), "{:?}", r.findings);
    assert!(listed(&r, "no known motion mode"));
}

#[test]
fn a_mode_code_does_not_take_the_axis_words() {
    for code in ["G9", "G61", "G64", "G98", "G94", "G40", "G69", "G17"] {
        let r = run("linuxcnc", &format!("S500 M3\nG1 F5 X0 Y0\n{code} Z-2"));
        assert_eq!(ids(&r), ["soft-limit"], "{code}");
        assert!(r.skipped.is_empty(), "{code}: {:?}", r.skipped);
    }
}
