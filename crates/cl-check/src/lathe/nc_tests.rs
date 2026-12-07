use super::*;

const PROG: &str = "%
O0001 (TURNING CENTER 2-AXIS)
G21 G18 G40 G80 G99
(SETUP: Turning)
(OPERATION: Bore finish - BORING - G54)
G54
(T0101 BR-1000 - BORING BAR)
T0101
G50 S5000
G97 S4000 M03
G00 X10.4 Z41.6
G01 X11.978 Z41.6 F0.01
G01 Z45.2 F0.03
G00 X10.4
M05
(OPERATION: Neck - Part - GROOVE FINISH - G54)
T0202
G00 X20.1 Z30.
G01 X16. F0.0133
G28 U0 W0
M30
%
";

#[test]
fn operations_and_moves_are_read_with_lines_and_radius() {
    let ops = read(PROG, true).unwrap();
    assert_eq!(ops.len(), 2);
    assert_eq!(ops[0].name, "Bore finish");
    assert_eq!(ops[0].kind, "BORING");
    assert_eq!(ops[0].tool, Some(101));
    let m = &ops[0].moves;
    assert_eq!(m.len(), 4);
    assert_eq!((m[0].line, m[0].kind, m[0].from), (11, Kind::Rapid, None));
    assert_eq!(m[0].to, [5.2, 41.6]);
    assert_eq!(m[1].from, Some([5.2, 41.6]));
    assert_eq!(m[1].to, [5.989, 41.6]);
    // Z-only and X-only moves keep the other axis.
    assert_eq!(m[2].to, [5.989, 45.2]);
    assert_eq!(m[3].to, [5.2, 45.2]);
    assert_eq!(ops[1].name, "Neck - Part", "a name may hold ' - '");
    assert_eq!(ops[1].tool, Some(202));
    assert_eq!(ops[1].moves.len(), 2);
    assert_eq!(ops[1].moves[1].to, [8.0, 30.0]);
}

#[test]
fn radius_programs_are_read_as_given() {
    let ops = read("(OPERATION: a - B - G54)\nG00 X5. Z1.\n", false).unwrap();
    assert_eq!(ops[0].moves[0].to, [5.0, 1.0]);
}

#[test]
fn threading_moves_are_left_out_and_the_operation_is_marked() {
    let t = "(OPERATION: Thread - THREADING - G54)
G00 X30.1 Z77.4
G01 X9.5 Z77.4 F0.05
G32 Z76.65 F1.5
G32 Z75.9 F1.5
G00 X30.1 Z75.9
";
    let ops = read(t, true).unwrap();
    assert!(ops[0].threaded);
    assert_eq!(
        ops[0].moves.len(),
        3,
        "infeed and rapids stay, G32 does not"
    );
    assert_eq!(
        ops[0].moves[2].from, None,
        "G32 leaves the position unknown"
    );
}

#[test]
fn what_cannot_be_read_is_refused_with_its_line() {
    let cases = [
        ("G02 X10. Z5. R2.", "arc moves"),
        ("G41 G01 X10. Z5.", "G41"),
        ("G71 U1. R0.5", "G71"),
        ("G91 G01 X1.", "G91"),
        ("G01 U1. W2.", "U and W"),
        ("G50 X100. Z100.", "G50"),
        ("G01 X10. Z5. F0.1", "unknown position"),
        ("G00 X10.", "unknown position"),
        ("X10. Z5.", "no G00 or G01"),
        ("G00 X1x", "has no number"),
        ("G00 $5", "unexpected"),
        ("T1.5", "not a tool number"),
    ];
    for (blk, want) in cases {
        let t = format!("(OPERATION: a - B - G54)\n{blk}\n");
        let e = read(&t, true).unwrap_err();
        assert!(e.contains("line 2"), "{blk}: {e}");
        assert!(e.contains(want), "{blk}: {e}");
    }
}

#[test]
fn a_move_before_any_operation_is_refused() {
    let e = read("G00 X1. Z1.\n", true).unwrap_err();
    assert!(e.contains("before the first OPERATION"), "{e}");
    let e = read("T0101\n", true).unwrap_err();
    assert!(e.contains("before the first OPERATION"), "{e}");
}

#[test]
fn degenerate_input_gives_a_clean_result() {
    assert_eq!(read("", true).unwrap(), vec![]);
    assert_eq!(read("%\n(only a comment)\n%\n", true).unwrap(), vec![]);
    let long = format!("(OPERATION: a - B - G54)\nG00 X{} Z1.\n", "9".repeat(400));
    let e = read(&long, true).unwrap_err();
    assert!(e.contains("not finite"), "{e}");
}
