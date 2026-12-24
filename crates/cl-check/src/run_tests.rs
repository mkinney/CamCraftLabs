//! Tests for the case runner and its OpenCAMLib argv. Source: our own design.

use super::*;

use crate::axis_report::{axis_findings, nc_oracle_result};
use crate::findings::Kind;

#[test]
fn exec_prefix_local_and_ssh() {
    assert_eq!(
        Exec::new("local", "c").expect("local exec").prefix,
        ["docker", "exec", "-i", "c"]
    );
    assert_eq!(
        Exec::new("h", "c").expect("ssh exec").prefix[..5],
        ["ssh", "-o", "BatchMode=yes", "--", "h"]
    );
}

#[test]
fn a_container_name_with_shell_words_is_refused() {
    assert!(Exec::new("local", "c; touch PWNED").is_err());
    assert!(Exec::new("local", "c && rm -rf /").is_err());
    assert!(Exec::new("local", "").is_err());
    assert!(Exec::new("local", "cam-1.0_x").is_ok());
    // A host that starts with `-` stays a destination: `--` before it.
    let prefix = Exec::new("-oProxyCommand=touch PWNED", "c")
        .expect("destination host")
        .prefix;
    assert_eq!(
        prefix[..5],
        [
            "ssh",
            "-o",
            "BatchMode=yes",
            "--",
            "-oProxyCommand=touch PWNED"
        ]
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
    let axis = index::unit([0.433013, -0.5, 0.75]).expect("tilted tool axis");
    let frame = index::frame(axis);
    let (args, first) = index::oracle_args(
        "/w/py/ocl_drop.py",
        "/w/cc/indexed.obj",
        &frame,
        &case.op,
        file.tolerance.stock_to_leave_levels,
    );
    assert_eq!(first, vec![0, 1, 2]);
    assert_eq!(args[0], "/w/py/ocl_drop.py");
    let (flag, flat) = args[1].split_once('=').expect("frame argument");
    assert_eq!(flag, "--frame");
    assert_eq!(flat.split(',').count(), 9);
    assert_ne!(
        flat,
        "1.000000000000,0.000000000000,0.000000000000,0.000000000000,1.000000000000,0.000000000000,0.000000000000,0.000000000000,1.000000000000"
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
    let (found, error) = axis_findings(&case, &[], &nc, &cl, &file.tolerance);
    assert_eq!(error, None);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].kind, Kind::AxisMismatch);
    assert_eq!(found[0].line, Some(11));
    assert_eq!(found[0].at, turn_point);
    assert!((found[0].depth - 10.0).abs() < 1e-9);
    assert_eq!(found[0].count, 2);
}

#[test]
fn axis_findings_join_the_nc_report_and_survive_an_oracle_failure() {
    let finding = Finding {
        kind: Kind::AxisMismatch,
        op: "Front pocket".into(),
        line: Some(14),
        at: [10.243, -40.0, 12.743],
        depth: 10.0,
        count: 30,
    };
    let ok = PathCheck {
        stats: PathStats {
            feed_moves: 3,
            ..PathStats::default()
        },
        findings: vec![],
        seconds: 1.0,
    };
    let (check, error) = nc_oracle_result(Ok(ok), vec![finding.clone()], 4);
    assert_eq!(error, None);
    let check = check.expect("oracle report");
    assert_eq!(check.stats.feed_moves, 3);
    assert_eq!(check.findings.len(), 1);
    assert_eq!(check.findings[0].kind, Kind::AxisMismatch);
    assert_eq!(check.findings[0].line, Some(14));
    assert_eq!(check.findings[0].at, [10.243, -40.0, 12.743]);

    let (check, error) = nc_oracle_result(Err("oracle down".into()), vec![finding], 4);
    assert_eq!(error.as_deref(), Some("oracle down"));
    let check = check.expect("axis findings survive the oracle failure");
    assert_eq!(check.stats.feed_moves, 4);
    assert_eq!(check.findings.len(), 1);
    assert_eq!(check.findings[0].kind, Kind::AxisMismatch);
    assert_eq!(check.findings[0].line, Some(14));
    assert_eq!(check.findings[0].at, [10.243, -40.0, 12.743]);

    let (check, error) = nc_oracle_result(Err("oracle down".into()), vec![], 4);
    assert!(check.is_none());
    assert_eq!(error.as_deref(), Some("oracle down"));
}

#[test]
fn failing_program_is_an_error() {
    // Windows has no sh and no cat (CamCraftLabs#1132); its `sort` ends the last line.
    let (fails, echoes, abc): (&[&str], &str, &[u8]) = if cfg!(windows) {
        let script = "more >nul & echo oops 1>&2 & exit 3";
        (&["cmd", "/C", script], "sort", b"abc\r\n")
    } else {
        let script = "cat >/dev/null; echo oops >&2; exit 3";
        (&["sh", "-c", script], "cat", b"abc")
    };
    let e = Exec {
        prefix: fails.iter().map(|w| w.to_string()).collect(),
    };
    let err = e.run(&[], b"x").expect_err("fails");
    assert!(err.contains("oops"));
    let ok = Exec {
        prefix: vec![echoes.into()],
    };
    assert_eq!(ok.run(&[], b"abc").expect("runs"), abc);
}
