//! The cl-check result in the card (CamCraftLabs#181): `review-card build
//! --clcheck-report FILE` reads the JSON of `cl-check run --json FILE`. Pass
//! with no finding, fail with one cited line for each finding, an error for a
//! broken report, and `not-run` with the reason without a report.

use std::path::{Path, PathBuf};
use std::process::Command;

use review_card::checks::{CheckResult, CheckStatus};

const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

/// A real `cl-check run --json` report: the path checks of the two 3D
/// catalog cases, 0 findings (docs/clcheck-report.md).
fn pass_report() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pilot/clcheck/results/path-catalog.json")
}

/// Two cases: the `rf-dip` seeded fault with its two gouges (the lines and
/// depths of pilot/clcheck/results/path-seeded.txt), and a clean case.
fn fail_report() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/clcheck-fail.json")
}

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("review-card-clc-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("mkdir");
    d
}

fn tree(root: &Path, name: &str, text: &str) -> PathBuf {
    let dir = root.join(name);
    let case = dir.join("examples/catalog/3d/rest");
    std::fs::create_dir_all(&case).expect("mkdir");
    std::fs::write(case.join("rest.nc"), text).expect("write");
    dir
}

/// Builds a card with the CLI, `report` passed as --clcheck-report when
/// given. Returns success, stderr, and the card's cl-check result.
fn build(tag: &str, report: Option<&Path>) -> (bool, String, Option<CheckResult>) {
    let root = scratch(tag);
    let base = tree(&root, "base", "G0 X1\n");
    let head = tree(&root, "head", "G0 X2\n");
    let out = root.join("cards");
    let mut args: Vec<String> = [
        "build",
        "--pr",
        "1",
        "--head",
        HEAD,
        "--base",
        "b",
        "--base-dir",
        base.to_str().expect("utf8"),
        "--head-dir",
        head.to_str().expect("utf8"),
        "--out",
        out.to_str().expect("utf8"),
    ]
    .map(String::from)
    .to_vec();
    if let Some(r) = report {
        args.push("--clcheck-report".to_string());
        args.push(r.to_str().expect("utf8").to_string());
    }
    let o = Command::new(env!("CARGO_BIN_EXE_review-card"))
        .args(&args)
        .output()
        .expect("spawn");
    let dir = review_card::card_dir(&out, 1, HEAD);
    let check = review_card::read(&dir)
        .ok()
        .and_then(|c| c.checks.into_iter().find(|k| k.name == "cl-check"));
    std::fs::remove_dir_all(&root).expect("rm");
    (
        o.status.success(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
        check,
    )
}

#[test]
fn a_clean_report_is_a_pass() {
    let (ok, err, k) = build("pass", Some(&pass_report()));
    assert!(ok, "{err}");
    let k = k.expect("cl-check on the card");
    assert_eq!(k.status, CheckStatus::Pass, "{k:?}");
    assert!(k.findings.is_empty());
    assert_eq!(
        k.detail,
        "2 case(s) checked (NC drop-cutter 2, CL drop-cutter 2, simulation 0); 0 findings, 0 errors"
    );
}

#[test]
fn a_report_with_findings_fails_with_one_cited_line_each() {
    let (ok, err, k) = build("fail", Some(&fail_report()));
    assert!(ok, "{err}");
    let k = k.expect("cl-check on the card");
    assert_eq!(k.status, CheckStatus::Fail);
    assert_eq!(
        k.findings,
        vec![
            "seed/rf-dip: nc gouge line 2294 [3D Finish Parallel] at X9.710 Y3.338 Z9.318, depth 0.302 mm (3 points)",
            "seed/rf-dip: nc gouge line 2295 [3D Finish Parallel] at X9.655 Y3.532 Z9.378, depth 0.236 mm (3 points)",
        ]
    );
    assert!(k.detail.ends_with("2 findings, 0 errors"), "{}", k.detail);
}

#[test]
fn a_broken_report_is_an_error_and_writes_no_card() {
    let dir = scratch("broken-src");
    let bad = dir.join("bad.json");
    // The shared findings form (`--format json`), not the `--json` report.
    std::fs::write(&bad, r#"{"findings":[]}"#).expect("write");
    let (ok, err, k) = build("broken", Some(&bad));
    assert!(!ok, "a broken report must not build a card");
    assert!(err.contains("cl-check report"), "{err}");
    assert!(k.is_none());
    let missing = dir.join("none.json");
    let (ok, err, _) = build("missing", Some(&missing));
    assert!(!ok);
    assert!(err.contains("none.json"), "{err}");
    std::fs::remove_dir_all(&dir).expect("rm");
}

#[test]
fn no_report_keeps_the_check_not_run_with_the_reason() {
    let (ok, err, k) = build("none", None);
    assert!(ok, "{err}");
    let k = k.expect("cl-check on the card");
    assert_eq!(k.status, CheckStatus::NotRun);
    assert_eq!(k.detail, review_card::clcheck::NOT_RUN_WHY);
}

/// A report written by cl-check's own serializer reads back: the card and
/// cl-check cannot drift apart unseen.
#[test]
fn a_report_of_cl_checks_own_serializer_reads_back() {
    use cl_check::findings::{Finding, Kind, PathStats, StockStats};
    use cl_check::report::{CaseReport, PathCheck, StockCheck};
    let f = |kind, line| Finding {
        kind,
        op: "Op".into(),
        line,
        at: [1.0, 2.0, 3.0],
        depth: 0.5,
        count: 4,
    };
    let r = CaseReport {
        case: "3d/x".into(),
        nc: Some(PathCheck {
            stats: PathStats::default(),
            findings: vec![f(Kind::RapidGouge, Some(9)), f(Kind::StockToLeave, Some(3))],
            seconds: 1.0,
        }),
        cl: Some(PathCheck {
            stats: PathStats::default(),
            findings: vec![f(Kind::AxisMismatch, Some(5))],
            seconds: 1.0,
        }),
        sim: Some(StockCheck {
            rewritten_lines: vec![],
            stats: StockStats::default(),
            findings: vec![f(Kind::SimGouge, None), f(Kind::Leftover, None)],
            sim_seconds: 1.0,
            compare_seconds: 1.0,
        }),
        errors: vec!["oracle stopped".into()],
    };
    let json = serde_json::to_string_pretty(&vec![r]).expect("json");
    let k = review_card::clcheck::check(&json).expect("reads back");
    assert_eq!(k.status, CheckStatus::Fail);
    assert_eq!(k.findings.len(), 6, "{:?}", k.findings);
    assert!(k.findings[0].starts_with("3d/x: nc rapid gouge line 9 [Op]"));
    assert!(k.findings[1].starts_with("3d/x: nc stock to leave line 3"));
    assert!(k.findings[2].contains("cl axis mismatch CL move 5"));
    assert!(k.findings[2].ends_with("depth 0.500 deg (4 points)"));
    assert!(k.findings[3].starts_with("3d/x: sim simulated gouge [Op] at X1.000"));
    assert!(k.findings[4].starts_with("3d/x: sim leftover [Op]"));
    assert_eq!(k.findings[5], "3d/x: error: oracle stopped");
}
