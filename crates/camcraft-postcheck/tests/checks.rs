//! Seeded faults: each check fires on a small program with one fault, cites its fact, and stays
//! quiet on the same program without the fault (CamCraftLabs#663).

use camcraft_postcheck::{Binding, Cite, Limits, Severity, check};

/// A clean start for an inch program on any control.
const HEAD: &str = "G20 G17 G90 G91.1 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\nS1000 M3\nG0 X0 Y0 Z1\n";

/// `(line, check, severity)` of each finding of `body` after [`HEAD`] (lines counted from the head).
fn run(control: &str, body: &str) -> Vec<(usize, &'static str, Severity)> {
    let b = Binding::builtin(control).expect("binding");
    let r = check(&format!("{HEAD}{body}"), &b, None).expect("check");
    for f in &r.findings {
        if let Cite::Fact { fact, .. } = &f.cite {
            assert!(fact.page > 0 && !fact.source.is_empty());
        }
    }
    r.findings
        .iter()
        .map(|f| (f.line, f.check, f.severity))
        .collect()
}

fn fires(control: &str, body: &str, id: &str) -> bool {
    run(control, body).iter().any(|f| f.1 == id)
}

#[test]
fn clean_programs_have_no_findings() {
    let body = "G1 Z-0.1 F10\nG2 X1 Y1 I1 J0\nG3 X0 Y0 R1\nG0 Z1\nG83 X1 Y1 Z-0.5 R0.1 Q0.1 F5\nX2\nG80\nG0 Z1\nM5\nM30\n";
    for c in [
        "linuxcnc",
        "tormach-pathpilot",
        "haas-ngc-mill",
        "fanuc-0if-mc",
    ] {
        assert_eq!(run(c, body), [], "{c}");
    }
}

#[test]
fn modal_group_conflict() {
    assert!(fires("linuxcnc", "G90 G91 X1\n", "modal-group"));
    assert!(fires("haas-ngc-mill", "G0 G1 X1 F5\n", "modal-group"));
    // FANUC: the last code of a group wins; no fact makes it an alarm.
    assert!(!fires("fanuc-0if-mc", "G0 G1 X1 F5\n", "modal-group"));
}

#[test]
fn canned_cycles() {
    assert!(fires(
        "linuxcnc",
        "G83 X1 Y1 Z-0.5 R0.1 F5\n",
        "cycle-words"
    ));
    assert!(fires(
        "tormach-pathpilot",
        "G73 X1 Y1 Z-0.5 Q0.1 F5\n",
        "cycle-words"
    ));
    assert!(fires("haas-ngc-mill", "G81 X1 Y1 R0.1 F5\n", "cycle-words"));
    // Q kept from the first hole of the same cycle run is enough.
    assert!(!fires(
        "linuxcnc",
        "G83 X1 Y1 Z-0.5 R0.1 Q0.1 F5\nG83 X2\n",
        "cycle-words"
    ));
    assert!(fires(
        "linuxcnc",
        "G83 X1 Y1 Z-0.5 R0.1 Q-0.1 F5\n",
        "peck-positive"
    ));
    assert!(!fires(
        "fanuc-0if-mc",
        "G83 X1 Y1 Z-0.5 R0.1 Q-0.1 F5\n",
        "peck-positive"
    ));
    assert!(fires(
        "fanuc-0if-mc",
        "G83 X1 Y1 Z-0.5 R0.1 Q0 F5\n",
        "peck-positive"
    ));
    assert!(fires(
        "tormach-pathpilot",
        "G81 X1 Y1 Z0.2 R0.1 F5\n",
        "cycle-r-below-z"
    ));
    assert!(fires("linuxcnc", "G81 R0.1 F5\n", "cycle-axis-word"));
    assert!(fires(
        "linuxcnc",
        "G41 D1 G1 X1 F5\nG81 X1 Y1 Z-0.5 R0.1\n",
        "cycle-under-comp"
    ));
    assert!(fires(
        "linuxcnc",
        "G93\nG81 X1 Y1 Z-0.5 R0.1 F5\n",
        "cycle-inverse-time"
    ));
    assert!(fires("linuxcnc", "G80 X1\n", "axis-after-cancel"));
}

#[test]
fn state_before_motion() {
    let b = Binding::builtin("linuxcnc").expect("b");
    let r = check("G20 G17 G90\nG0 X1 Y1\n", &b, None).expect("check");
    assert!(
        r.findings
            .iter()
            .any(|f| f.check == "set-before-motion" && f.line == 2)
    );
    let b = Binding::builtin("haas-ngc-mill").expect("b");
    let r = check("G17 G90 G54\nG0 X1 Y1\n", &b, None).expect("check");
    assert!(r.findings.iter().any(|f| f.check == "set-before-motion"));
    // G53 is in machine coordinates: no work offset is needed for it.
    let b = Binding::builtin("linuxcnc").expect("b");
    let r = check("G20\nG53 G0 Z0\nG54\nG0 X1\n", &b, None).expect("check");
    assert!(r.findings.is_empty(), "{:?}", r.findings);
}

#[test]
fn tool_change() {
    let b = Binding::builtin("linuxcnc").expect("b");
    let r = check("G20 G54\nM6\n", &b, None).expect("check");
    assert!(r.findings.iter().any(|f| f.check == "tool-change-no-tool"));
    assert!(fires(
        "linuxcnc",
        "G41 D1 G1 X1 F5\nT2 M6\n",
        "tool-change-under-comp"
    ));
    assert!(fires(
        "tormach-pathpilot",
        "T2 M6\nM3 S1000\nG1 X1 F5\n",
        "length-after-change"
    ));
    assert!(!fires(
        "tormach-pathpilot",
        "T2 M6\nG43 H2\nM3 S1000\nG1 X1 F5\n",
        "length-after-change"
    ));
}

#[test]
fn spindle() {
    assert!(fires(
        "linuxcnc",
        "M5\nG86 X1 Y1 Z-0.5 R0.1 F5\n",
        "spindle-for-cycle"
    ));
    let f = run("linuxcnc", "M5\nG1 X1 F5\nG1 X2\n");
    let own: Vec<_> = f.iter().filter(|f| f.1 == "spindle-at-feed").collect();
    assert_eq!(own.len(), 1, "once per tool: {f:?}");
    assert_eq!(own[0].2, Severity::Warning);
    // A probe move is not a cut, and a tool that has probed is a probe.
    assert!(!fires("linuxcnc", "M5\nG38.2 Z-1 F5\n", "spindle-at-feed"));
    assert!(!fires(
        "linuxcnc",
        "M5\nG38.2 Z-1 F5\nG91 G1 Z0.1\nG90\n",
        "spindle-at-feed"
    ));
    assert!(!fires(
        "haas-ngc-mill",
        "M5\nG31 Z-1 F5\nG91 G1 Z0.1\nG90\n",
        "spindle-at-feed"
    ));
    // A new tool is a cutter again until it probes.
    assert!(fires(
        "linuxcnc",
        "M5\nG38.2 Z-1 F5\nT2 M6\nG43 H2\nG1 X1\n",
        "spindle-at-feed"
    ));
}

#[test]
fn feed() {
    let b = Binding::builtin("linuxcnc").expect("b");
    let r = check("G20 G54\nG1 X1\nG1 X2\n", &b, None).expect("check");
    assert_eq!(
        r.findings.iter().filter(|f| f.check == "feed-set").count(),
        1
    );
    assert!(fires("fanuc-0if-mc", "G1 X1 F0\n", "feed-set"));
    assert!(fires(
        "linuxcnc",
        "G93\nG1 X1 F2\nG1 X2\n",
        "inverse-time-every-block"
    ));
    assert!(fires(
        "linuxcnc",
        "G93\nG1 X1 F2\nG94\nG1 X2\n",
        "new-feed-after-switch"
    ));
    assert!(!fires(
        "linuxcnc",
        "G93\nG1 X1 F2\nG94 F10\nG1 X2\n",
        "new-feed-after-switch"
    ));
}

#[test]
fn arcs() {
    // Start (0,0), centre (1,0); end (1,1.01): radius 1 against 1.01.
    assert!(fires(
        "linuxcnc",
        "G1 Z0 F5\nG2 X1 Y1.01 I1 J0\n",
        "arc-radius"
    ));
    assert!(!fires(
        "linuxcnc",
        "G1 Z0 F5\nG2 X1 Y1.0004 I1 J0\n",
        "arc-radius"
    ));
    // PathPilot cites the tighter 0.0002 in of the 24R manual (a warning).
    let f = run("tormach-pathpilot", "G1 Z0 F5\nG2 X1 Y1.0004 I1 J0\n");
    assert!(
        f.iter()
            .any(|f| f.1 == "arc-radius" && f.2 == Severity::Warning)
    );
    assert!(fires(
        "linuxcnc",
        "G1 Z0 F5\nG2 X0 Y0 R1\n",
        "arc-radius-endpoint"
    ));
    assert!(fires("linuxcnc", "G1 Z0 F5\nG2 X1 Y1\n", "arc-no-size"));
    assert!(fires(
        "haas-ngc-mill",
        "G1 Z0 F5\nG2 X1 Y1 R1 I1\n",
        "arc-radius-and-centre"
    ));
    assert!(fires(
        "haas-ngc-mill",
        "G1 Z0 F5\nG2 X1 Y1 I1 K1\n",
        "arc-off-plane-centre"
    ));
    // In G18 the centre words are I and K.
    assert!(!fires(
        "haas-ngc-mill",
        "G18\nG1 Z0 F5\nG2 X1 Z1 I1 K0\n",
        "arc-off-plane-centre"
    ));
}

#[test]
fn o_word_branches_are_not_evaluated() {
    // A conditional M2 must not end the program for the rest of the walk.
    let body =
        "o100 if [#5070 EQ 1]\nM2\no100 endif\no200 do\nG1 X1\no200 while [#1 LT 2]\nG1 X2 F5\n";
    let b = Binding::builtin("linuxcnc").expect("b");
    let r = check(&format!("{HEAD}{body}"), &b, None).expect("check");
    assert!(r.findings.is_empty(), "{:?}", r.findings);
    assert_eq!(r.checked.feed_moves, 1);
    assert!(r.skipped.iter().any(|s| s.reason.contains("O-word")));
}

#[test]
fn a_probe_move_leaves_the_position_unknown() {
    // After G38.2 an incremental arc cannot be checked: its start is unknown.
    let body = "G1 Z0 F5\nG38.2 X1 F5\nG2 X0 Y1 I-1 J0\n";
    let b = Binding::builtin("linuxcnc").expect("b");
    let r = check(&format!("{HEAD}{body}"), &b, None).expect("check");
    assert!(r.findings.iter().all(|f| f.check != "arc-radius"));
    assert!(r.skipped.iter().any(|s| s.reason.contains("unknown")));
    assert_eq!(r.checked.arc_radii_compared, 0);
}

#[test]
fn soft_limits() {
    let b = Binding::builtin("linuxcnc").expect("b");
    let l = Limits::from_json(
        r#"{"units":"mm","source":"test machine","x":[-50,50],"z":[-100,30],"spindle_max":5000,"feed_max":1000}"#,
    )
    .expect("limits");
    let prog = format!("{HEAD}G0 X1.9\nG0 X2.1\nG0 X2.2\nG1 X0 F50\nS6000\nG2 X0 Y0 I-2 J0 F5\n");
    let r = check(&prog, &b, Some(&l)).expect("check");
    let soft: Vec<_> = r
        .findings
        .iter()
        .filter(|f| f.check == "soft-limit")
        .collect();
    // X 2.1 in = 53.34 mm; the full circle about X-2 reaches X-4 in = -101.6 mm.
    assert_eq!(soft.len(), 2, "{soft:?}");
    assert!(soft[0].message.contains("2 points"));
    assert!(r.findings.iter().any(|f| f.check == "feed-max"));
    assert!(r.findings.iter().any(|f| f.check == "spindle-max"));
    assert!(r.fails());
}
