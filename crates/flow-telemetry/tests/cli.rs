//! The command end to end over a small saved snapshot (tests/data): a report,
//! a comparison, the workflow filter, the output file and the usage errors.
//! No network: every run reads the snapshot with --input.

use std::path::PathBuf;
use std::process::{Command, Output};

fn snapshot() -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/snapshot.json")
        .display()
        .to_string()
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_flow-telemetry"))
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("cannot run flow-telemetry: {e}"))
}

fn stdout(o: &Output) -> String {
    assert!(
        o.status.success(),
        "exit {:?}: {}",
        o.status.code(),
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8_lossy(&o.stdout).to_string()
}

#[test]
fn report_of_one_range() {
    let s = snapshot();
    let md = stdout(&run(&[
        "report",
        "--input",
        &s,
        "--from",
        "2026-12-01",
        "--to",
        "2026-12-04",
    ]));
    assert!(md.starts_with("# Flow telemetry: example/repo, 2026-12-01 → 2026-12-04\n"));
    assert!(md.contains("| opened | 2 |\n"));
    assert!(md.contains("| merged | 1 |\n"));
    assert!(md.contains("| open at the end of the range | 1 |\n"));
    // PR 1: draft 1 h, ready 2 h, merge-ready 9 h.
    assert!(md.contains("| draft: median | 1.0 |\n"));
    assert!(md.contains("| merge-ready: median | 9.0 |\n"));
    assert!(md.contains("| by role COLLABORATOR | 1 |\n"));
    // The gate was red from 04:00 to 05:00 on 2026-12-01.
    assert!(md.contains("| red minutes | 60 |\n"));
}

#[test]
fn compare_two_ranges_with_and_without_a_workflow_filter() {
    let s = snapshot();
    let args = [
        "compare",
        "--input",
        &s,
        "--a",
        "2026-12-01..2026-12-04",
        "--b",
        "2026-12-04..2026-12-08",
    ];
    let md = stdout(&run(&args));
    assert!(md.contains("compared with 2026-12-04 → 2026-12-08"));
    assert!(md.contains("| merged | 1 | 1 | 0 |\n"));
    assert!(md.contains("| by role OWNER | 0 | 2 | +2 |\n"));
    // The nightly workflow failed at 02:20 on 2026-12-06 and stays red to the
    // end of the snapshot (2026-12-08): 45 h 40 min.
    assert!(md.contains("| red minutes | 60 | 2740 | +2680 |\n"), "{md}");
    let mut only_gate = args.to_vec();
    only_gate.extend(["--workflow", "gate.yml"]);
    let md = stdout(&run(&only_gate));
    assert!(md.contains("| red minutes | 60 | 0 | -60 |\n"), "{md}");
    assert!(md.contains("these workflows only: gate.yml."));
}

#[test]
fn out_writes_the_report_to_a_file() {
    let s = snapshot();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let out = dir.join("flow-telemetry-cli-out.md");
    let o = run(&[
        "report",
        "--input",
        &s,
        "--from",
        "2026-12-01",
        "--to",
        "2026-12-08",
        "--out",
        &out.display().to_string(),
    ]);
    assert!(stdout(&o).is_empty());
    let text = std::fs::read_to_string(&out).unwrap_or_default();
    assert!(text.contains("## Red main"));
}

fn fails_with(args: &[&str], text: &str) {
    let o = run(args);
    assert_eq!(o.status.code(), Some(2), "{args:?}");
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains(text), "{args:?}: {err}");
}

#[test]
fn usage_errors_exit_2() {
    let s = snapshot();
    fails_with(&[], "usage:");
    fails_with(&["report", "--bogus", "x"], "unknown argument `--bogus`");
    fails_with(
        &["report", "--input", &s, "--to", "2026-12-04"],
        "--from is required",
    );
    fails_with(
        &[
            "report",
            "--input",
            &s,
            "--from",
            "2026-11-30",
            "--to",
            "2026-12-04",
        ],
        "earlier --since",
    );
    fails_with(
        &[
            "report",
            "--input",
            &s,
            "--from",
            "2026-12-04",
            "--to",
            "2026-12-01",
        ],
        "at or before it starts",
    );
    fails_with(
        &[
            "report",
            "--input",
            &s,
            "--repo",
            "o/r",
            "--from",
            "2026-12-01",
            "--to",
            "2026-12-04",
        ],
        "give one of --repo and --input",
    );
    fails_with(
        &[
            "compare",
            "--input",
            &s,
            "--a",
            "2026-12-01",
            "--b",
            "2026-12-01..2026-12-02",
        ],
        "is not <from>..<to>",
    );
}
