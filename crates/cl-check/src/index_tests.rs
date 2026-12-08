use super::*;

const MACHINE: &str = r#"{"machine":{"machine":{"axes":[
  {"name":"X"},
  {"name":"B","rotary":true,"axis":[0,1,0],"turns_part":false,"parent":"A","chain_order":1},
  {"name":"A","rotary":true,"axis":[1,0,0],"turns_part":false,"chain_order":0}]}}}"#;

fn close(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-5)
}

fn tilt_head() -> Vec<Rotary> {
    rotary_from_camproj(MACHINE).expect("reads")
}

#[test]
fn rotary_axes_come_in_chain_order() {
    let r = tilt_head();
    assert_eq!(r.iter().map(|r| r.letter).collect::<String>(), "AB");
    assert_eq!(r[1].axis, [0.0, 1.0, 0.0]);
}

#[test]
fn a_part_turning_axis_is_refused() {
    let j = MACHINE.replace(
        "\"turns_part\":false,\"chain_order\":0",
        "\"turns_part\":true",
    );
    assert!(
        rotary_from_camproj(&j)
            .expect_err("refused")
            .contains("turns the part")
    );
    assert!(rotary_from_camproj("{}").is_err());
}

#[test]
fn tool_axes_match_the_catalog_indexed_case() {
    // The CL axes in the indexed catalog project (CamCraft's own output).
    let r = tilt_head();
    assert!(close(tool_axis(&r, &[90.0, 0.0]), [0.0, -1.0, 0.0]));
    assert!(close(tool_axis(&r, &[-90.0, 0.0]), [0.0, 1.0, 0.0]));
    // The tilted pocket posts A33.69 B25.659 (the README's A30 B30 is the
    // CAM input; the post solves the machine angles for the same axis).
    assert!(close(
        tool_axis(&r, &[33.69, 25.659]),
        [0.433013, -0.5, 0.75]
    ));
    assert!(!close(tool_axis(&r, &[30.0, 30.0]), [0.433013, -0.5, 0.75]));
    assert!(close(tool_axis(&r, &[0.0, 0.0]), Z));
}

#[test]
fn the_frame_takes_the_axis_to_z_and_is_a_rotation() {
    for a in [
        [0.0, -1.0, 0.0],
        [0.433013, -0.5, 0.75],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, -1.0],
        Z,
        [-0.3, 0.4, -0.866],
    ] {
        let a = unit(a).expect("unit");
        let m = frame(a);
        assert!(close(apply(&m, a), Z), "{a:?}");
        // Orthonormal rows, determinant +1: lengths and angles are kept.
        for i in 0..3 {
            for j in 0..3 {
                let d: f64 = (0..3).map(|k| m[i][k] * m[j][k]).sum();
                assert!((d - f64::from(u8::from(i == j))).abs() < 1e-9);
            }
        }
        let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
        assert!((det - 1.0).abs() < 1e-9);
    }
}

#[test]
fn groups_split_by_axis_and_turn_the_moves() {
    let mv = |axis, from, to| crate::Move {
        line: 1,
        kind: crate::MoveKind::Feed,
        from,
        to,
        arc: None,
        op: 0,
        axis,
    };
    let down = [0.0, -1.0, 0.0];
    let moves = [
        mv(Z, [0.0, 0.0, 1.0], [1.0, 0.0, 1.0]),
        mv(down, [2.0, -13.0, 3.0], [2.0, -14.0, 3.0]),
        mv(Z, [1.0, 0.0, 1.0], [2.0, 0.0, 1.0]),
    ];
    let g = groups(&moves);
    assert_eq!(g.len(), 2);
    assert_eq!(g[0].1.len(), 2);
    assert_eq!(g[0].1[0].from, [0.0, 0.0, 1.0]);
    // Along the tool axis: depth 13 then 14 (z grows in the tool frame).
    let (a, b) = (g[1].1[0].from, g[1].1[0].to);
    assert!((a[2] - 13.0).abs() < 1e-9 && (b[2] - 14.0).abs() < 1e-9);
    assert!((a[0] - 2.0).abs() < 1e-9);
    // A move with an unknown start stays unknown.
    let mut u = mv(down, [f64::NAN; 3], [2.0, -14.0, 3.0]);
    u.kind = crate::MoveKind::Rapid;
    assert!(groups(&[u])[0].1[0].from.iter().all(|v| v.is_nan()));
}

#[test]
fn a_posted_axis_that_differs_from_the_cl_axis_is_found_at_its_line() {
    let mv = |line, op, axis| crate::Move {
        line,
        kind: crate::MoveKind::Feed,
        from: [0.0; 3],
        to: [0.0; 3],
        arc: None,
        op,
        axis,
    };
    let down = [0.0, -1.0, 0.0];
    let wrong = tool_axis(&tilt_head(), &[80.0, 0.0]);
    let cl = [mv(0, 0, down), mv(0, 1, Z)];
    let nc = [mv(12, 0, wrong), mv(13, 0, wrong), mv(40, 1, Z)];
    let m = axis_mismatches(&nc, &cl, 0.01);
    assert_eq!(m.len(), 1);
    assert_eq!((m[0].line, m[0].op), (12, 0));
    assert!((m[0].degrees - 10.0).abs() < 1e-6);
    assert!(axis_mismatches(&[mv(12, 0, down)], &cl, 0.01).is_empty());
}

#[test]
fn to_part_turns_a_tool_frame_point_back() {
    for a in [[0.0, -1.0, 0.0], [0.433013, -0.5, 0.75], Z] {
        let frame = frame(unit(a).expect("unit"));
        let p = [1.25, -2.5, 13.0];
        assert!(close(to_part(&frame, apply(&frame, p)), p), "{a:?}");
    }
}

#[test]
fn keys_group_equal_axes_and_angles_are_measured() {
    assert_eq!(key([0.0, -1.0, 0.0]), key([1e-9, -1.0, -1e-9]));
    assert_ne!(key([0.0, -1.0, 0.0]), key([0.0, 1.0, 0.0]));
    assert!((angle_between([0.0, 0.0, 1.0], [0.0, -1.0, 0.0]) - 90.0).abs() < 1e-9);
    assert!(unit([0.0; 3]).is_err());
}
