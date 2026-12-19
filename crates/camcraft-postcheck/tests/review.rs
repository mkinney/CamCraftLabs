//! Programs that the walk must not pass, or must not fail, because of what it loses track of:
//! machine moves, tool changes, work offsets, and lines that it does not evaluate
//! (CamCraftLabs#663, the reviews of its pull request).

use camcraft_postcheck::{Binding, Limits, Report, Severity, check};

const HEAD: &str = "G20 G17 G90 G91.1 G94 G40 G49 G80\nG54\nT1 M6\nG43 H1\nS1000 M3\nG0 X0 Y0 Z1\n";

fn raw(control: &str, text: &str) -> Report {
    let b = Binding::builtin(control).expect("binding");
    check(text, &b, None).expect("check")
}

fn body(control: &str, text: &str) -> Report {
    raw(control, &format!("{HEAD}{text}"))
}

fn count(r: &Report, id: &str) -> usize {
    r.findings.iter().filter(|f| f.check == id).count()
}

fn skipped(r: &Report, part: &str) -> bool {
    r.skipped.iter().any(|s| s.reason.contains(part))
}

#[test]
fn a_machine_move_does_not_hide_the_missing_state() {
    for first in ["G53 G0 Z0", "G28", "G91 G28 Z0\nG90"] {
        let r = raw("linuxcnc", &format!("G20 G17 G90\n{first}\nG0 X1 Y1\n"));
        assert_eq!(count(&r, "set-before-motion"), 1, "{first}");
        let r = raw("linuxcnc", &format!("G20 G17 G90\n{first}\nG54\nG0 X1\n"));
        assert_eq!(count(&r, "set-before-motion"), 0, "{first}");
    }
    let r = raw("fanuc-0if-mc", "G21\nG28 Z0\nG0 X1 Y1\nG1 X2 F100\n");
    assert_eq!(count(&r, "set-before-motion"), 2, "plane and distance mode");
    // The units count for a machine move, and are reported once.
    let r = raw("haas-ngc-mill", "G17 G90 G54\nG53 G0 Z0\nG0 X1\n");
    let lines: Vec<usize> = r.findings.iter().map(|f| f.line).collect();
    assert_eq!(lines, [2]);
}

#[test]
fn a_tool_change_stops_the_spindle() {
    let text = "G1 X1 F5\nG0 Z1\nT2 M6\nG43 H2\nG1 X2 F5\n";
    for c in ["linuxcnc", "haas-ngc-mill", "tormach-pathpilot"] {
        assert_eq!(count(&body(c, text), "spindle-at-feed"), 1, "{c}");
    }
    let cycle = "T2 M6\nG43 H2\nG86 X1 Y1 Z-0.5 R0.1 F5\n";
    assert!(body("linuxcnc", cycle).fails());
    // PathPilot has no fact that M6 stops the spindle: a warning, and the cited check is listed.
    let r = body("tormach-pathpilot", cycle);
    assert!(!r.fails() && skipped(&r, "since the tool change"));
    assert_eq!(count(&r, "spindle-at-feed"), 1);
    // The change runs before the M3 of its block.
    let r = body("linuxcnc", "T2 M6 S1000 M3\nG43 H2\nG1 X2 F5\n");
    assert!(r.findings.is_empty(), "{:?}", r.findings);
}

#[test]
fn a_line_that_is_not_evaluated_leaves_the_position_unknown() {
    // The centre is at X1 Y0 only when the arc starts at X0 Y0.
    let arc = "G2 X1 Y1 I1 J0 F5\n";
    for line in [
        "G1 X#1 Y3",
        "o<sub> call",
        "M98 P100",
        "#5221 = 2.",
        "o100 if[#1 EQ 1]\nG1 X3\no100 endif",
        "o100 if [#1 EQ 1]\nG91\no100 endif",
        "G55",
        "T2 M6\nM3",
    ] {
        let r = body("linuxcnc", &format!("G1 X0 Y0 F5\n{line}\n{arc}"));
        assert_eq!(r.checked.arc_radii_compared, 0, "{line}");
        assert_eq!(count(&r, "arc-radius"), 0, "{line}");
    }
    for line in [
        "#1 = 2.",
        "o100 if [#1 EQ 1]\n(DEBUG, x)\no100 endif",
        "G54",
    ] {
        let r = body("linuxcnc", &format!("G1 X0 Y0 F5\n{line}\n{arc}"));
        assert_eq!(r.checked.arc_radii_compared, 1, "{line}");
    }
}

#[test]
fn a_line_that_is_not_evaluated_makes_no_false_finding() {
    // The call may set everything; the words with an expression set their modes.
    for text in [
        "o<setup> call\nG1 X1\nG86 X1 Z-0.5 R0.1\n",
        "M5\nS#1 M3\nG1 X1 F#2\nG1 X2\n",
        "G83 X1 Y1 Z#1 R0.1 Q#2 F5\nG83 X2\n",
        "M5\no100 if [#1 EQ 1]\nM3\no100 endif\nG1 X1 F5\n",
    ] {
        let r = body("linuxcnc", text);
        assert!(r.findings.is_empty(), "{text}: {:?}", r.findings);
    }
    let r = raw("linuxcnc", "o<setup> call\nG0 X1\n");
    assert!(r.findings.is_empty() && skipped(&r, "first motion"));
}

#[test]
fn a_subroutine_definition_does_not_run_where_it_stands() {
    let sub = "o<s> sub\nG54 G20\nG1 X1 F5\no<s> endsub\n";
    let r = raw("linuxcnc", &format!("{sub}G20\nG0 X1\n"));
    assert_eq!(count(&r, "set-before-motion"), 1);
}

#[test]
fn a_goto_target_has_no_known_state() {
    let text = "G1 X0 Y0 F5\nIF [#1 EQ 1] GOTO 20\nG1 X0 Y0\nN20 G17\nG2 X1 Y1 I1 J0\n";
    assert_eq!(body("fanuc-0if-mc", text).checked.arc_radii_compared, 0);
}

#[test]
fn o_words_need_no_space_before_the_bracket() {
    let text = "o100 do\nG1 X1 F5\no100 while[#1 LT 2]\nG83 X1 Y1 Z-0.5 R0.1 Q0 F5\n";
    assert_eq!(count(&body("linuxcnc", text), "peck-positive"), 1);
    let text = "o100 if[#1 EQ 1]\nM2\no100 endif\nG1 X1 F5\n";
    let r = body("linuxcnc", text);
    assert!(r.findings.is_empty(), "{:?}", r.findings);
}

#[test]
fn a_fanuc_dwell_in_x_is_not_a_move() {
    let b = Binding::builtin("fanuc-0if-mc").expect("b");
    let l = Limits::from_json(r#"{"units":"in","source":"t","x":[-5,5]}"#).expect("limits");
    let text = format!("{HEAD}G1 X0 Y0 F5\nG04 X9.\nG1 Y1\n");
    let r = check(&text, &b, Some(&l)).expect("check");
    assert!(r.findings.is_empty(), "{:?}", r.findings);
    assert_eq!(r.checked.feed_moves, 2);
}

#[test]
fn a_different_cycle_needs_its_own_depth() {
    let text = "G81 X1 Y1 Z-0.5 R0.1 F5\nG83 X2 Q0.1\n";
    for c in ["tormach-pathpilot", "linuxcnc", "haas-ngc-mill"] {
        assert_eq!(count(&body(c, text), "cycle-words"), 1, "{c}");
    }
    // PathPilot keeps R; FANUC keeps all cycle data until it is changed or cancelled.
    let r = body(
        "tormach-pathpilot",
        "G81 X1 Y1 Z-0.5 R0.1 F5\nG73 X2 Z-0.5 Q0.1\n",
    );
    assert_eq!(count(&r, "cycle-words"), 0);
    let r = body("fanuc-0if-mc", "G73 X1 Y1 Z-0.5 R0.1 Q0.1 F5\nG83 X2\n");
    assert_eq!(count(&r, "cycle-words"), 0);
}

#[test]
fn linuxcnc_cycle_depth() {
    let r = body("linuxcnc", "G81 X1 Y1 R0.1 F5\n");
    assert_eq!(count(&r, "cycle-words"), 1);
    let r = body("linuxcnc", "G81 X1 Y1 Z0.2 R0.1 F5\n");
    assert_eq!(count(&r, "cycle-r-below-z"), 1);
}

#[test]
fn limits_with_no_program_units_are_listed() {
    let b = Binding::builtin("tormach-pathpilot").expect("b");
    let l = Limits::from_json(r#"{"units":"in","source":"t","x":[-5,5]}"#).expect("limits");
    let r = check("G17 G90 G54\nG0 X99 Y99\nG0 X98\n", &b, Some(&l)).expect("check");
    let n = r
        .skipped
        .iter()
        .filter(|s| s.reason.contains("limits not applied"));
    assert_eq!(n.count(), 1);
}

#[test]
fn a_machine_feed_move_needs_a_feed_and_an_arc_needs_its_chord() {
    let r = raw("linuxcnc", "G20 G54\nS1000 M3\nG53 G1 X1 Y1\n");
    let f: Vec<_> = r.findings.iter().map(|f| (f.check, f.severity)).collect();
    assert_eq!(f, [("feed-set", Severity::Error)]);
    let r = body("linuxcnc", "G2 X3 Y0 R1 F5\n");
    assert!(skipped(&r, "longer than 2R"));
}
