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
