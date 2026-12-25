use super::*;

fn ops() -> Vec<String> {
    vec!["Rough".to_string(), "Finish".to_string()]
}

#[test]
fn reads_lines_arcs_and_operations() {
    let nc = "%\nO0001 (VMC)\nG21\n(OPERATION: Rough - 3D POCKET - G54)\nG90 G17\nT01 M6\n\
              G00 X0. Y0. Z10.\nG01 Z-1. F100.\nX10.\nG03 X20. Y0. I5. J0.\n\
              (OPERATION: Finish - 3D FINISH - G54)\nG02 X10. Y0. R5.\n";
    let m = read(nc, &ops()).expect("reads");
    assert_eq!(m.len(), 5);
    assert_eq!(m[0].kind, MoveKind::Rapid);
    assert_eq!(m[1].line, 8);
    assert_eq!(m[1].to, [0.0, 0.0, -1.0]);
    assert_eq!(m[2].to, [10.0, 0.0, -1.0]);
    let a = m[3].arc.expect("arc");
    assert_eq!(a.center, [15.0, 0.0]);
    assert!(a.ccw);
    assert_eq!(m[3].op, 0);
    assert_eq!(m[4].op, 1);
    let b = m[4].arc.expect("arc");
    assert!((b.center[0] - 15.0).abs() < 1e-9 && b.center[1].abs() < 1e-9);
    assert!(!b.ccw);
}

#[test]
fn r_arc_picks_the_short_or_long_side() {
    // Quarter circle from (10,0) to (0,10) about the origin, ccw: short side.
    let c = r_center([10.0, 0.0, 0.0], [0.0, 10.0, 0.0], 10.0, true).expect("centre");
    assert!(c[0].abs() < 1e-9 && c[1].abs() < 1e-9);
    // The same chord with R negative: the long arc, centre at (10,10).
    let c = r_center([10.0, 0.0, 0.0], [0.0, 10.0, 0.0], -10.0, true).expect("centre");
    assert!((c[0] - 10.0).abs() < 1e-9 && (c[1] - 10.0).abs() < 1e-9);
}

#[test]
fn incremental_and_inch() {
    let nc = "(OPERATION: Rough - X)\nG20 G90 G00 X1. Y0. Z1.\nG91 G01 X1. F10.\n";
    let m = read(nc, &ops()).expect("reads");
    assert!((m[1].to[0] - 50.8).abs() < 1e-9);
    assert!((m[1].to[2] - 25.4).abs() < 1e-9);
}

#[test]
fn g28_makes_z_unknown_until_stated() {
    let nc = "(OPERATION: Rough - X)\nG90 G00 X0 Y0 Z5\nG91 G28 Z0\nG90\nG00 X1 Y1\nG00 Z5\nG01 Z0 F100\n";
    let m = read(nc, &ops()).expect("reads");
    assert_eq!(m.last().map(|m| m.from), Some([1.0, 1.0, 5.0]));
    let bad = "(OPERATION: Rough - X)\nG90 G00 X0 Y0 Z5\nG91 G28 Z0\nG90 G01 X1 F100\n";
    assert!(read(bad, &ops()).is_err());
}

#[test]
fn refuses_what_the_pilot_does_not_model() {
    let o = ops();
    assert!(read("(OPERATION: Rough - X)\nG18\n", &o).is_err());
    assert!(read("(OPERATION: Rough - X)\nG81 X0 Y0 Z-1 R1\n", &o).is_err());
    assert!(read("(OPERATION: Nope - X)\n", &o).is_err());
    assert!(read("G00 X0 Y0 Z0\n", &o).is_err());
    assert!(read("(OPERATION: Rough - X)\nG00 X0 Y0 Z0\nG02 X1 Y0\n", &o).is_err());
}

#[test]
fn comments_and_semicolons_are_not_code() {
    let (code, c) = split_comments("G01 X1. (a) Y2. ; tail");
    assert_eq!(code.trim(), "G01 X1.  Y2.");
    assert_eq!(c, vec!["a".to_string(), " tail".to_string()]);
}

fn tilt_head() -> Vec<crate::index::Rotary> {
    use crate::index::Rotary;
    vec![
        Rotary {
            letter: 'A',
            axis: [1.0, 0.0, 0.0],
            turns_part: false,
            pivot: [0.0; 3],
        },
        Rotary {
            letter: 'B',
            axis: [0.0, 1.0, 0.0],
            turns_part: false,
            pivot: [0.0; 3],
        },
    ]
}

/// A 4th axis A about X that turns the part, the program origin on its
/// centre line (the wrapped catalog case, CamCraftLabs#129).
fn table_a() -> Vec<crate::index::Rotary> {
    vec![crate::index::Rotary {
        letter: 'A',
        axis: [1.0, 0.0, 0.0],
        turns_part: true,
        pivot: [0.0; 3],
    }]
}

fn close(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9)
}

#[test]
fn a_table_axis_turns_machine_positions_into_the_part_frame() {
    let one = ["Front".to_string()];
    // A90 about X: the machine point (1, 0, 10) is the part point
    // (1, -10, 0), and the tool axis in the part frame is -Y.
    let nc = "(OPERATION: Front - X)\nG90 G53 G0 Z0\nG0 A90.\nG0 X1 Y0\nG0 Z10\n\
              G1 Z9 F100\nG1 X2\nG93 G1 X3 A100. F50\nG94 G0 Z20\n";
    let m = read_indexed(nc, &one, &table_a()).expect("reads");
    let kinds: Vec<MoveKind> = m.iter().map(|m| m.kind).collect();
    assert_eq!(
        kinds,
        [
            MoveKind::Rapid,
            MoveKind::Rapid,
            MoveKind::Rapid,
            MoveKind::Feed,
            MoveKind::Feed,
            MoveKind::Simultaneous,
            MoveKind::Rapid
        ]
    );
    // The rotary-only block moves the part under the tool: a rapid with
    // an unknown path, at the line that holds the word.
    assert_eq!(m[0].line, 3);
    assert!(m[0].from.iter().all(|v| v.is_nan()));
    assert!(close(m[0].axis, [0.0, -1.0, 0.0]));
    assert!(close(m[2].to, [1.0, -10.0, 0.0]));
    assert!(close(m[3].from, [1.0, -10.0, 0.0]));
    assert!(close(m[3].to, [1.0, -9.0, 0.0]));
    assert!(close(m[4].to, [2.0, -9.0, 0.0]));
    // The feed that turns A: its end is turned by the new angle.
    let a = 100.0f64.to_radians();
    assert!(close(m[5].to, [3.0, -9.0 * a.sin(), 9.0 * a.cos()]));
    assert!(close(m[5].axis, [0.0, -a.sin(), a.cos()]));
    assert!(close(m[5].from, [2.0, -9.0, 0.0]));
    // A turn of a full 360 degrees inside a feed is still simultaneous.
    let ring = "(OPERATION: Front - X)\nG0 X0 Y0 Z10 A0\nG1 Z9 F100\nG1 A360.\n";
    let r = read_indexed(ring, &one, &table_a()).expect("reads");
    assert_eq!(r[2].kind, MoveKind::Simultaneous);
}

#[test]
fn a_table_arc_must_hold_a_still_with_the_axis_along_z() {
    let one = ["Front".to_string()];
    let ok = "(OPERATION: Front - X)\nG0 X0 Y0 Z5 A0\nG1 Z1 F100\nG3 X2 Y0 I1 J0\n";
    let m = read_indexed(ok, &one, &table_a()).expect("reads");
    assert!(m[2].arc.is_some());
    let turning = ok.replace("G3 X2 Y0 I1 J0", "G3 X2 Y0 I1 J0 A10.");
    let e = read_indexed(&turning, &one, &table_a()).expect_err("refused");
    assert!(e.contains("line 4") && e.contains("turns the part"), "{e}");
    let tilted = ok.replace("A0", "A90.");
    let e = read_indexed(&tilted, &one, &table_a()).expect_err("refused");
    assert!(e.contains("tilted"), "{e}");
}

#[test]
fn rotary_words_set_the_tool_axis_and_the_turning_move_starts_unknown() {
    let nc = "(OPERATION: Front - X)\nG90 G00 X0 Y-40 Z5\n\
              G00 X0 Y-40 Z5 A90. B0.\nG01 X0 Y-20 Z5 F100\n\
              G00 A0.\nG00 X1 Y-20 Z5\nG01 X2 Y-20 Z5 F100\n";
    let m = read_indexed(nc, &["Front".to_string()], &tilt_head()).expect("reads");
    assert_eq!(m.len(), 5);
    assert_eq!(m[0].axis, [0.0, 0.0, 1.0]);
    // The block that turns the head: new axis, start unknown.
    assert!((m[1].axis[1] + 1.0).abs() < 1e-9);
    assert!(m[1].from.iter().all(|v| v.is_nan()));
    assert_eq!(m[1].to, [0.0, -40.0, 5.0]);
    assert_eq!(m[2].from, [0.0, -40.0, 5.0]);
    // A rotary-only block turns the head; the next move's start is unknown.
    assert_eq!(m[3].axis, [0.0, 0.0, 1.0]);
    assert!(m[3].from.iter().all(|v| v.is_nan()));
    assert_eq!(m[4].from, [1.0, -20.0, 5.0]);
}

#[test]
fn a_turned_part_is_refused_without_rotary_axes_and_arcs_need_axis_z() {
    let one = ["Front".to_string()];
    let plain = read("(OPERATION: Front - X)\nG90 G00 X0 Y0 Z5 A0.\n", &one).expect("reads");
    assert_eq!(plain[0].axis, [0.0, 0.0, 1.0]);
    let e = read("(OPERATION: Front - X)\nG90 G00 X0 Y0 Z5 A90.\n", &one).expect_err("turned");
    assert!(e.contains("line 2") && e.contains("the word A"), "{e}");
    let arc = "(OPERATION: Front - X)\nG90 G00 X0 Y0 Z5 A90. B0.\nG03 X1 Y1 I1 J0 F100\n";
    let e = read_indexed(arc, &one, &tilt_head()).expect_err("refused");
    assert!(e.contains("line 3") && e.contains("arc"), "{e}");
}

#[test]
fn an_arc_with_a_centre_and_no_end_point_is_a_full_circle() {
    let start = "(OPERATION: Rough - X)\nG90 G17 G00 X0 Y0 Z0\n";
    let m = read(&format!("{start}G02 I5. F100.\nJ2.\n"), &ops()).expect("reads");
    assert_eq!(m.len(), 3);
    assert_eq!((m[1].from, m[1].to), ([0.0; 3], [0.0; 3]));
    assert_eq!(m[1].arc.map(|a| a.center), Some([5.0, 0.0]));
    assert_eq!(m[2].arc.map(|a| a.center), Some([0.0, 2.0]));
    for bad in ["G02 R5. F100.", "G01 I5. F100."] {
        assert!(read(&format!("{start}{bad}\n"), &ops()).is_err(), "{bad}");
    }
}

#[test]
fn the_moves_before_a_refused_line_are_read() {
    let nc = "(OPERATION: Rough - X)\nG54 G00 X0 Y0 Z0\nG01 X1 F100\nG55\nG01 X2\n";
    let (m, why) = read_until(nc, &ops(), &[]);
    assert_eq!(m.iter().map(|m| m.line).collect::<Vec<_>>(), [2, 3]);
    assert!(why.is_some_and(|e| e.starts_with("line 4:")));
    assert!(read(nc, &ops()).is_err());
}
