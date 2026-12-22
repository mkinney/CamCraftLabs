//! Probe moves that LinuxCNC or PathPilot refuses (no length, too short, in G93), and G27 to G30
//! while a drilling cycle is active on FANUC (CamCraftLabs#663). Our own programs.

use camcraft_postcheck::{Binding, Category, Report, check};

const HEAD: &str = "G21 G17 G90 G94 G40 G49 G80\nG54\nT99 M6\nG43 H99\nG0 X0 Y0 Z5\nF100\n";
/// The line of the first block after [`HEAD`].
const FIRST: usize = 7;
const LINUXCNC: &str = "linuxcnc";
const PATHPILOT: &str = "tormach-pathpilot";
const HAAS: &str = "haas-ngc-mill";
const FANUC: &str = "fanuc-0if-mc";

fn after_head(control: &str, body: &str) -> Report {
    let b = Binding::builtin(control).expect("binding");
    check(&format!("{HEAD}{body}"), &b, None).expect("check")
}

/// `(line of the body, check)` of each finding of the new checks.
fn found(control: &str, body: &str) -> Vec<(usize, &'static str)> {
    let r = after_head(control, body);
    let ours = ["probe-length", "probe-inverse-time", "code-in-cycle"];
    let hit = r.findings.iter().filter(|f| ours.contains(&f.check));
    hit.map(|f| (f.line + 1 - FIRST, f.check)).collect()
}

/// `(line of the body, reason)` of each listed line whose reason has `part`.
fn listed(control: &str, body: &str, part: &str) -> Vec<usize> {
    let r = after_head(control, body);
    let hit = r.skipped.iter().filter(|s| s.reason.contains(part));
    hit.map(|s| s.line + 1 - FIRST).collect()
}

#[test]
fn a_probe_move_with_no_length_is_refused_on_linuxcnc() {
    for code in ["G38.2", "G38.3", "G38.4", "G38.5"] {
        for body in [
            format!("{code} Z5\n"),
            format!("{code} X0 Y0 Z5\n"),
            format!("G91 {code} Z0\n"),
        ] {
            assert_eq!(found(LINUXCNC, &body), [(1, "probe-length")], "{body}");
        }
        // LinuxCNC has no least length other than zero.
        assert_eq!(found(LINUXCNC, &format!("{code} Z4.9\n")), [], "{code}");
    }
    let r = after_head(LINUXCNC, "G38.2 Z5\n");
    let f = r.findings.first().expect("a finding");
    assert_eq!(
        f.message,
        "G38.2 ends where it starts: the probe does not move"
    );
    assert!(format!("{}", f.cite).contains("p. 950"), "{}", f.cite);
}

#[test]
fn a_probe_move_that_is_too_short_is_refused_on_pathpilot() {
    assert_eq!(found(PATHPILOT, "G38.2 Z4.8\n"), [(1, "probe-length")]);
    assert_eq!(found(PATHPILOT, "G91 G38.3 Z-0.2\n"), [(1, "probe-length")]);
    // The limit itself, and a length over two axes.
    assert_eq!(found(PATHPILOT, "G91 G38.2 Z-0.254\n"), []);
    assert_eq!(found(PATHPILOT, "G38.2 X0.2 Y0.2\n"), []);
    // 0.02 in is long enough, 0.005 in is not.
    assert_eq!(found(PATHPILOT, "G20\nG91 G38.2 Z-0.02\n"), []);
    let inch = "G20\nG91 G38.2 Z-0.005\n";
    assert_eq!(found(PATHPILOT, inch), [(2, "probe-length")]);
    let r = after_head(PATHPILOT, inch);
    let f = r.findings.iter().find(|f| f.check == "probe-length");
    assert_eq!(
        f.expect("a finding").message,
        "G38.2 moves 0.0050 in, less than the 0.01 in that the control needs"
    );
}

#[test]
fn a_probe_move_of_unknown_length_is_listed() {
    let part = "its start is not known";
    // The first probe stops where it touches, so the length of the second is not known.
    let twice = "G38.2 Z-5\nG38.4 Z5\n";
    for control in [LINUXCNC, PATHPILOT] {
        assert_eq!(found(control, twice), [], "{control}");
        assert_eq!(listed(control, twice, part), [2], "{control}");
    }
    // Incremental words are the length, whatever the start.
    let back = "G38.2 Z-5\nG91 G38.4 Z1\nG38.4 Z0\n";
    assert_eq!(found(LINUXCNC, back), [(3, "probe-length")]);
    assert!(listed(LINUXCNC, back, part).is_empty());
    // One known axis is long enough for any move of the others.
    let side = "G38.2 Z-5\nG0 X0\nG38.2 X10 Z-5\n";
    assert_eq!(found(PATHPILOT, side), []);
    assert!(listed(PATHPILOT, side, part).is_empty());
    // A rotary axis may move: its position is not followed.
    assert_eq!(found(LINUXCNC, "G38.2 Z5 A90\n"), []);
    assert_eq!(listed(LINUXCNC, "G38.2 Z5 A90\n", part), [1]);
    // Under a rotation the move is listed once, for the transform.
    let turned = "G10 L2 P1 R45\nG38.2 Z5\n";
    assert_eq!(found(LINUXCNC, turned), []);
    assert!(listed(LINUXCNC, turned, part).is_empty());
    assert_eq!(listed(LINUXCNC, turned, "rotated"), [2]);
    // With no units the least length of PathPilot is not known.
    let b = Binding::builtin(PATHPILOT).expect("binding");
    let r = check("G91 G38.2 Z-0.1 F5\n", &b, None).expect("check");
    assert!(r.findings.iter().all(|f| f.check != "probe-length"));
    let units = |s: &camcraft_postcheck::report::Skipped| s.reason.contains("units are not known");
    assert!(r.skipped.iter().any(units));
}

#[test]
fn a_probe_move_in_inverse_time_feed_is_refused_on_pathpilot() {
    let body = "G93\nG38.2 Z-5 F10\nG94\nG91 G38.4 Z2 F100\n";
    assert_eq!(found(PATHPILOT, body), [(2, "probe-inverse-time")]);
    // The facts of LinuxCNC do not name G93 here.
    assert_eq!(found(LINUXCNC, body), []);
}

#[test]
fn probe_moves_are_not_covered_on_fanuc() {
    // Haas is covered by its G31 rules (tests/skip_words.rs).
    for (control, covered) in [
        (LINUXCNC, true),
        (PATHPILOT, true),
        (HAAS, true),
        (FANUC, false),
    ] {
        let r = after_head(control, "G0 X1\n");
        let open = r.not_covered().any(|c| c == Category::ProbeMoves);
        assert_eq!(open, !covered, "{control}");
    }
}

#[test]
fn a_reference_return_in_a_cycle_is_refused_on_fanuc() {
    for code in ["G27", "G28", "G29", "G30"] {
        for cycle in ["G81", "G73", "G84"] {
            let body = format!("{cycle} X1 Y1 Z-2 R1 Q1 F100\nX2\nG91 {code} Z0\n");
            assert_eq!(found(FANUC, &body), [(3, "code-in-cycle")], "{body}");
            // The facts of the other controls do not refuse it.
            for control in [LINUXCNC, PATHPILOT, HAAS] {
                assert_eq!(found(control, &body), [], "{control}");
            }
        }
    }
    let r = after_head(FANUC, "G81 X1 Z-2 R1 F100\nG91 G28 Z0\n");
    let f = r.findings.iter().find(|f| f.check == "code-in-cycle");
    let f = f.expect("a finding");
    assert_eq!(
        f.message,
        "G28 while the canned cycle G81 is active: no G80"
    );
    assert!(format!("{}", f.cite).contains("p. 412"), "{}", f.cite);
}

#[test]
fn a_cancelled_cycle_allows_the_reference_return() {
    let cycle = "G81 X1 Y1 Z-2 R1 F100";
    for end in [
        "G80\nG91 G28 Z0",
        "G80 G91 G28 Z0",
        // A group 01 code ends the cycle too.
        "G0 Z50\nG91 G28 Z0",
    ] {
        assert_eq!(found(FANUC, &format!("{cycle}\n{end}\n")), [], "{end}");
    }
    let part = "whether a canned cycle is active";
    // After a call, or a fine boring cycle that the walk does not follow, it is not known.
    for unknown in ["M98 P100", "G76 X1 Y1 Z-2 R1 Q1 F100"] {
        let body = format!("{unknown}\nG91 G28 Z0\n");
        assert_eq!(found(FANUC, &body), [], "{unknown}");
        assert_eq!(listed(FANUC, &body, part), [2], "{unknown}");
    }
    assert!(listed(FANUC, "G91 G28 Z0\n", part).is_empty());
}
