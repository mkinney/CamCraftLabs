//! Tests for the case runner and its OpenCAMLib argv. Source: our own design.

use super::*;

#[test]
fn exec_prefix_local_and_ssh() {
    assert_eq!(
        Exec::new("local", "c").prefix,
        ["docker", "exec", "-i", "c"]
    );
    assert_eq!(
        Exec::new("h", "c").prefix[..4],
        ["ssh", "-o", "BatchMode=yes", "h"]
    );
}

#[test]
fn oracle_cutter_indices_follow_the_frame_and_mesh_arguments() {
    let file = CaseFile::parse(include_str!("../../../pilot/clcheck/cases.toml")).expect("cases");
    let case = file
        .case
        .iter()
        .find(|c| c.name == "multiaxis/indexed")
        .expect("indexed case")
        .clone();
    let frame = index::frame(index::Z);
    let (args, first) = index::oracle_args(
        "/w/py/ocl_drop.py",
        "/w/cc/indexed.obj",
        &frame,
        &case.op,
        file.tolerance.stock_to_leave_levels,
    );
    assert_eq!(first, vec![0, 1, 2]);
    assert_eq!(args[0], "/w/py/ocl_drop.py");
    assert_eq!(
        args[1],
        "--frame=1.000000000000,0.000000000000,0.000000000000,0.000000000000,1.000000000000,0.000000000000,0.000000000000,0.000000000000,1.000000000000"
    );
    assert_eq!(args[2], "/w/cc/indexed.obj");
    assert_eq!(&args[3..], ["flat:6:0", "flat:6:0", "flat:6:0"]);
}

#[test]
fn axis_findings_use_the_turning_block_and_its_part_point() {
    let file = CaseFile::parse(include_str!("../../../pilot/clcheck/cases.toml")).expect("cases");
    let case = file
        .case
        .iter()
        .find(|c| c.name == "multiaxis/indexed")
        .expect("indexed case")
        .clone();
    let down = [0.0, -1.0, 0.0];
    let angle = 10.0f64.to_radians();
    let wrong = [0.0, -angle.cos(), angle.sin()];
    let turn_point = [10.243, -40.0, 12.743];
    let mv = |line, kind, to| Move {
        line,
        kind,
        from: [0.0; 3],
        to,
        arc: None,
        op: 0,
        axis: wrong,
    };
    let nc = [
        mv(11, MoveKind::Rapid, turn_point),
        mv(12, MoveKind::Feed, [10.243, -13.0, 12.743]),
        mv(13, MoveKind::Feed, [7.074, -13.0, 12.743]),
    ];
    let cl = [Move {
        line: 0,
        kind: MoveKind::Feed,
        from: [0.0; 3],
        to: [10.243, -13.0, 12.743],
        arc: None,
        op: 0,
        axis: down,
    }];
    let found = axis_findings(&case, &nc, &cl, &file.tolerance);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].kind, Kind::AxisMismatch);
    assert_eq!(found[0].line, Some(11));
    assert_eq!(found[0].at, turn_point);
    assert!((found[0].depth - 10.0).abs() < 1e-9);
    assert_eq!(found[0].count, 2);
}

#[test]
fn failing_program_is_an_error() {
    let e = Exec {
        prefix: vec![
            "sh".into(),
            "-c".into(),
            "cat >/dev/null; echo oops >&2; exit 3".into(),
        ],
    };
    let err = e.run(&[], b"x").expect_err("fails");
    assert!(err.contains("oops"));
    let ok = Exec {
        prefix: vec!["cat".into()],
    };
    assert_eq!(ok.run(&[], b"abc").expect("runs"), b"abc");
}
