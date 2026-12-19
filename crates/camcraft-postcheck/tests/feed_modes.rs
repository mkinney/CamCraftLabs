//! The feed modes G93, G94 and G95: the feed maximum is a feed per minute, so an F with another
//! meaning is listed as not checked, and a switch needs a new F where a fact says so. Our own
//! programs (CamCraftLabs#663).

use camcraft_postcheck::{Binding, Limits, Report, check};

const HEAD: &str = "G21 G17 G90 G91.1 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\nS1000 M3\nG0 X0 Y0 Z0\n";
/// The line of the first block after [`HEAD`].
const FIRST: usize = 7;

fn run(control: &str, body: &str) -> Report {
    let b = Binding::builtin(control).expect("binding");
    let l = Limits::from_json(r#"{"units":"mm","source":"probe","feed_max":100}"#).expect("limits");
    check(&format!("{HEAD}{body}"), &b, Some(&l)).expect("check")
}

/// The lines, counted from the first block of the body, listed for `why`.
fn listed(r: &Report, why: &str) -> Vec<usize> {
    r.skipped
        .iter()
        .filter(|s| s.reason.starts_with("feed maximum not checked") && s.reason.contains(why))
        .map(|s| s.line + 1 - FIRST)
        .collect()
}

fn found(r: &Report, check: &str) -> Vec<usize> {
    r.findings
        .iter()
        .filter(|f| f.check == check)
        .map(|f| f.line + 1 - FIRST)
        .collect()
}

#[test]
fn a_feed_per_revolution_is_listed_until_g94() {
    for control in camcraft_postcheck::binding::BUILTIN {
        // 1 mm per revolution at 1000 rpm is ten times the limit.
        let body = "G1 X1 F50\nG95 G1 X10 F1\nX20\nG0 X0\nG2 X2 Y0 I1 J0\nG94 G1 X5 F50\nX6 F200\n";
        let r = run(control, body);
        assert_eq!(listed(&r, "G95"), [2, 3, 5], "{control}");
        assert_eq!(found(&r, "feed-max"), [7], "{control}");
    }
}

#[test]
fn inverse_time_and_an_unknown_feed_are_listed() {
    let r = run("linuxcnc", "G93 G1 X1 F200\nG94 F50 X2\n");
    assert_eq!(listed(&r, "G93"), [1]);
    let r = run("linuxcnc", "G1 X1 F#100\nX2\nX3 F50\n");
    assert_eq!(listed(&r, "F is not known"), [2]);
    let r = run("linuxcnc", "o<sub> call\nG90 G21 G54 G1 X1 F50\nG94 X2\n");
    assert_eq!(listed(&r, "the feed mode"), [2]);
}

#[test]
fn every_feed_move_meets_the_limit() {
    // Cycles (also incremental ones), probe moves and machine moves.
    for body in [
        "G81 X1 Z-1 R1 F200\n",
        "G91 G81 X1 Z-1 R1 F200\n",
        "G38.2 Z-1 F200\n",
        "G53 G1 Z-1 F200\n",
    ] {
        let r = run("linuxcnc", body);
        assert_eq!(found(&r, "feed-max"), [1], "{body}");
        let r = run("linuxcnc", &format!("G95 {body}"));
        assert_eq!(listed(&r, "G95"), [1], "G95 {body}");
        assert!(found(&r, "feed-max").is_empty(), "G95 {body}");
    }
}

#[test]
fn a_switch_needs_a_new_feed_and_cites_the_mode_it_goes_to() {
    for control in ["linuxcnc", "tormach-pathpilot"] {
        for (body, to) in [
            ("G1 X1 F50\nG95 X2\n", "G95"),
            ("G95 G1 X1 F1\nG94 X2\n", "G94"),
            ("G93 G1 X1 F1\nG95 X2\n", "G95"),
        ] {
            let r = run(control, body);
            let check = "new-feed-after-switch";
            assert_eq!(found(&r, check), [2], "{control} {body}");
            let f = r.findings.iter().find(|f| f.check == check);
            let cite = f.map(|f| f.cite.to_string()).unwrap_or_default();
            assert!(cite.contains(to), "{control} {body}: {cite}");
        }
        let r = run(control, "G1 X1 F50\nG95 X2 F1\nG95 X3\nG94 X4 F50\n");
        assert!(r.findings.is_empty(), "{control}: {:?}", r.findings);
    }
}

#[test]
fn g95_ends_inverse_time() {
    let r = run("linuxcnc", "G93 G1 X1 F1\nG95 X2 F1\nX3\nG81 X4 Z-1 R1\n");
    assert!(r.findings.is_empty(), "{:?}", r.findings);
}
