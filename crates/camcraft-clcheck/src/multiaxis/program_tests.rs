use super::*;
use crate::multiaxis::kin::tests::HEAD_HEAD;

fn kin() -> Kinematics {
    Kinematics::from_mch(HEAD_HEAD).expect("machine")
}

const PROG: &str = "%
(OPERATION: Rough - SWARF - G54)
G21 G90 G17 G94
G43.4 H1
G00 X0 Y0 Z25. A0. B0.
G00 X5 Y0 Z25. B90.
G01 X5 Y0 Z10. F100.
G01 X6 Y1 Z10. A5. B80. F500.
";

#[test]
fn moves_carry_line_operation_and_the_state_before() {
    let w = read(PROG, &kin()).expect("read");
    assert_eq!(w.len(), 4);
    assert_eq!(w[0].line, 5);
    assert_eq!(w[0].op, "Rough");
    assert!(
        w[0].rapid && w[0].from.is_none(),
        "the first move has no known start"
    );
    assert_eq!(
        w[1].from.as_ref().map(|s| s.angles.clone()),
        Some(vec![0.0, 0.0])
    );
    assert_eq!(w[1].to.angles, vec![0.0, 90.0]);
    assert!(!w[2].rapid);
    assert_eq!(w[3].to.xyz, [6.0, 1.0, 10.0]);
    assert_eq!(w[3].to.angles, vec![5.0, 80.0]);
    assert_eq!(w[3].from.as_ref().map(|s| s.xyz), Some([5.0, 0.0, 10.0]));
}

#[test]
fn a_rotary_only_block_is_a_move_and_modal_words_carry() {
    let w = read("(OPERATION: o)\nG0 X1 Y2 Z3 A0 B0\nA10\nX4\n", &kin()).expect("read");
    assert_eq!(w.len(), 3);
    assert_eq!(w[1].to.xyz, [1.0, 2.0, 3.0]);
    assert_eq!(w[1].to.angles, vec![10.0, 0.0]);
    assert_eq!(w[2].to.xyz, [4.0, 2.0, 3.0]);
}

#[test]
fn inches_and_incremental_moves() {
    let w = read("G20\nG0 X1 Y1 Z1 A0 B0\nG91\nG1 X1 A10 F5\n", &kin()).expect("read");
    assert_eq!(w[0].to.xyz, [25.4, 25.4, 25.4]);
    assert!((w[1].to.xyz[0] - 50.8).abs() < 1e-9);
    assert_eq!(w[1].to.angles, vec![10.0, 0.0], "angles are never scaled");
}

#[test]
fn a_move_to_home_makes_the_next_start_unknown() {
    let t = "G0 X0 Y0 Z0 A0 B0\nG53 G0 Z0\nG0 X1 Y1 Z5 A0 B0\nG1 X2 F5\n";
    let w = read(t, &kin()).expect("read");
    assert_eq!(w.len(), 3);
    assert!(w[1].from.is_none());
    assert!(w[2].from.is_some());
}

#[test]
fn arcs_cycles_and_unknown_feeds_are_refused_by_name() {
    let k = kin();
    let e = read("G0 X0 Y0 Z0 A0 B0\nG2 X1 Y1 I1 F5\n", &k)
        .expect_err("arc")
        .to_string();
    assert!(e.starts_with("line 2:") && e.contains("arcs"), "{e}");
    let e = read("G81 X0 Y0 Z-1 R2 F5\n", &k)
        .expect_err("cycle")
        .to_string();
    assert!(e.contains("canned cycle"), "{e}");
    let e = read("G1 X1 Y1 Z1 A0 B0 F5\n", &k)
        .expect_err("feed")
        .to_string();
    assert!(e.contains("unknown position"), "{e}");
    let e = read("X1\n", &k).expect_err("mode").to_string();
    assert!(e.contains("motion mode"), "{e}");
}

#[test]
fn codes_that_change_the_frame_are_refused_by_name() {
    let k = kin();
    for g in [
        "G68 X0 Y0 R30",
        "G68.2 X0 Y0 Z0 I0 J0 K0",
        "G51 X0 Y0 P2",
        "G52 X5",
        "G92 X0 Y0",
        "G51.1 X0",
    ] {
        let e = read(&format!("G0 X0 Y0 Z0 A0 B0\n{g}\n"), &k)
            .expect_err(g)
            .to_string();
        assert!(e.starts_with("line 2:") && e.contains("frame"), "{g}: {e}");
    }
    // The cancels are harmless.
    assert!(read("G69\nG50\nG50.1\nG92.1\nG0 X0 Y0 Z0 A0 B0\n", &k).is_ok());
}

#[test]
fn the_safe_start_block_with_g49_then_g43_4_reads() {
    let t = "G90 G17 G94 G54 G40 G49 G80\nG28 G91 Z0\nG90\nG00 A0. B0.\nG43.4 H1\nG00 X0 Y0 Z25. A0. B0.\nG01 X5 F100.\n";
    let w = read(t, &kin()).expect("read");
    assert_eq!(w.len(), 2);
    assert!(w[0].from.is_none(), "the start after G43.4 is unknown");
    assert!(w[1].from.is_some());
}

#[test]
fn a_cutting_move_after_g49_without_g43_4_is_refused() {
    let t = "G43.4 H1\nG0 X0 Y0 Z5 A0 B0\nG49\nG1 X5 Y0 Z5 F100\n";
    let e = read(t, &kin())
        .expect_err("move with control off")
        .to_string();
    assert!(e.starts_with("line 4:") && e.contains("G49"), "{e}");
    // A rotary-only move with control off reads, and the start after the
    // next G43.4 is unknown.
    let t = "G43.4 H1\nG0 X0 Y0 Z5 A0 B0\nG49\nG0 A10\nG43.4 H1\nG0 X1 Y1 Z5\n";
    let w = read(t, &kin()).expect("rotary only");
    assert_eq!(w.len(), 2);
    assert!(w[1].from.is_none());
}

#[test]
fn the_g43_height_block_after_a_tool_change_is_a_move() {
    // The first tool change (nothing known yet) and a later one after G28.
    let t = "G90 G49\nT01 M6\nG00 G43 H01 Z25.\nS9000 M3\nG43.4 H01\nG00 Z25.\nG00 X1 Y2 Z25. A0. B0.\nG01 Z10. F100.\nG49\nG91 G28 Z0\nG90\nT02 M6\nG00 G43 H02 Z-3.\nG43.4 H02\nG00 Z30.\n";
    let w = read(t, &kin()).expect("read");
    let at: Vec<_> = w.iter().map(|p| (p.line, p.to.xyz[2])).collect();
    // Line 13: its end height is checked although control is off.
    assert_eq!(at, [(7, 25.0), (8, 10.0), (13, -3.0), (15, 30.0)]);
    assert!(
        w[2].rapid && w[2].from.is_none() && w[3].from.is_none(),
        "the way from home is unknown"
    );
}

#[test]
fn any_other_move_with_control_off_stays_refused() {
    let k = kin();
    let refused = |t: &str| {
        read(t, &k)
            .expect_err(t)
            .to_string()
            .split(':')
            .next()
            .map(str::to_string)
    };
    let known = "G43.4 H1\nG0 X0 Y0 Z5 A0 B0\nG49\n";
    let tilted = "G43.4 H1\nG0 X0 Y0 Z5 A0 B30\nG49\nG28 Z0\n";
    for (t, line) in [
        ("G00 G43 H1 X1 Z25\n".to_string(), "line 1"),
        ("G00 G43 H1 Z25 A0\n".into(), "line 1"),
        ("G01 G43 H1 Z25 F100\n".into(), "line 1"),
        ("G91 G00 G43 H1 Z25\n".into(), "line 1"),
        ("G49\nG00 Z25\n".into(), "line 2"),
        (format!("{known}G00 G43 H1 Z25\n"), "line 4"),
        (format!("{tilted}G00 G43 H1 Z25\n"), "line 5"),
        ("G00 G43 H1 Z25\nG00 Z5\n".into(), "line 2"),
        ("G00 G43 H1 Z25\nG00 B30\n".into(), "line 2"),
    ] {
        assert_eq!(refused(&t).as_deref(), Some(line), "{t}");
    }
}

#[test]
fn a_three_axis_machine_reads_without_rotary_words() {
    let j = r#"{"kinematics":{"default":{"parts":[{"id":"b","type":"table","parts":[
        {"id":"z","name":"Z","type":"linear","parts":[{"id":"h","type":"head"}]}]}]}}}"#;
    let k = Kinematics::from_mch(j).expect("machine");
    let w = read("G0 X0 Y0 Z5\nG1 X5 F10\n", &k).expect("read");
    assert_eq!(w.len(), 2);
    assert!(w[1].to.angles.is_empty());
}
