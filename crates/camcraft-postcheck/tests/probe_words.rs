//! Probe moves that PathPilot refuses for their axis words: a turn of a rotary axis, and no X, Y or
//! Z word (CamCraftLabs#663). Our own programs.

use camcraft_postcheck::{Binding, Report, check};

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
    let ours = ["probe-rotary", "probe-linear-axis"];
    let hit = r.findings.iter().filter(|f| ours.contains(&f.check));
    hit.map(|f| (f.line + 1 - FIRST, f.check)).collect()
}

/// The line of the body of each listed line whose reason has `part`.
fn listed(control: &str, body: &str, part: &str) -> Vec<usize> {
    let r = after_head(control, body);
    let hit = r.skipped.iter().filter(|s| s.reason.contains(part));
    hit.map(|s| s.line + 1 - FIRST).collect()
}

#[test]
fn an_incremental_rotary_turn_in_a_probe_move_is_refused_on_pathpilot() {
    for code in ["G38.2", "G38.3", "G38.4", "G38.5"] {
        for letter in ['A', 'B', 'C'] {
            let body = format!("G91 {code} Z-2 {letter}15\n");
            assert_eq!(found(PATHPILOT, &body), [(1, "probe-rotary")], "{body}");
            // A word of zero does not turn the axis.
            let still = format!("G91 {code} Z-2 {letter}0\n");
            assert_eq!(found(PATHPILOT, &still), [], "{still}");
        }
    }
    let r = after_head(PATHPILOT, "G91 G38.2 Z-2 A-7.5\n");
    let f = r.findings.iter().find(|f| f.check == "probe-rotary");
    let f = f.expect("a finding");
    assert_eq!(f.message, "G38.2 turns the rotary axis A by -7.5 in G91");
    assert!(format!("{}", f.cite).contains("p. 11"), "{}", f.cite);
    // The modal probe mode goes on to the next block.
    let modal = "G91 G38.2 Z-2\nZ-1 B90\n";
    assert_eq!(found(PATHPILOT, modal), [(2, "probe-rotary")]);
}

#[test]
fn an_absolute_rotary_word_in_a_probe_move_is_listed_on_pathpilot() {
    let part = "the position of A is not followed";
    // The word may be the position the axis is at already, which is allowed.
    let body = "G0 A30\nG38.2 Z-2 A30\n";
    assert_eq!(found(PATHPILOT, body), []);
    assert_eq!(listed(PATHPILOT, body, part), [2]);
    // LinuxCNC's facts do not refuse a rotary axis in a probe move: nothing is listed for it.
    assert_eq!(found(LINUXCNC, body), []);
    assert!(listed(LINUXCNC, body, part).is_empty());
}

#[test]
fn a_probe_move_with_no_linear_axis_is_refused_on_pathpilot() {
    for body in ["G38.2 A10\n", "G91 G38.3 A0\n", "G38.2 F50\n"] {
        let hits = found(PATHPILOT, body);
        assert!(hits.contains(&(1, "probe-linear-axis")), "{body}: {hits:?}");
    }
    let r = after_head(PATHPILOT, "G38.2 A10\n");
    let f = r.findings.iter().find(|f| f.check == "probe-linear-axis");
    assert_eq!(
        f.expect("a finding").message,
        "G38.2 with no X, Y or Z word"
    );
    // With X, Y or Z the move passes; a block with no axis word in probe mode is not a move.
    assert_eq!(found(PATHPILOT, "G38.2 Z-2\nF20\n"), []);
    // In the modal probe mode a block with only U, V or W is a probe move with no X, Y or Z.
    for letter in ['U', 'V', 'W'] {
        let body = format!("G91 G38.2 Z-2\n{letter}1\n");
        assert_eq!(
            found(PATHPILOT, &body),
            [(2, "probe-linear-axis")],
            "{body}"
        );
        let named = format!("G38.2 {letter}1\n");
        assert_eq!(
            found(PATHPILOT, &named),
            [(1, "probe-linear-axis")],
            "{named}"
        );
    }
    // The other controls have no such rule.
    for control in [LINUXCNC, HAAS, FANUC] {
        assert_eq!(found(control, "G38.2 A10\n"), [], "{control}");
    }
}

#[test]
fn a_rotary_word_in_other_moves_is_not_a_probe_finding() {
    for body in ["G91 G1 Z-2 A15\n", "G1 A15\n", "G0 A0 B0 C0\n"] {
        assert_eq!(found(PATHPILOT, body), [], "{body}");
    }
}
