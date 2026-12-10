//! The `review-card` binary itself (CamCraftLabs#31): what the command line
//! passes to the library, the formula findings reports included. The library
//! behind it is pinned by the tests in src/ and by collect.rs.

use std::path::{Path, PathBuf};
use std::process::Command;

const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("review-card-cli-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("mkdir");
    d
}

/// A tree directory `build` accepts: one catalog program, posted with `text`.
fn tree(root: &Path, name: &str, text: &str) -> PathBuf {
    let dir = root.join(name);
    let case = dir.join("examples/catalog/2d/slots");
    std::fs::create_dir_all(&case).expect("mkdir");
    std::fs::write(case.join("slots.nc"), text).expect("write");
    dir
}

/// A findings report of the camcraft-oracle harness with one finding.
fn report(label: &str, camcraft_fn: &str) -> String {
    let c = formulas::check::Comparison {
        label: label.to_string(),
        camcraft_fn: camcraft_fn.to_string(),
        cases: 100,
        max_rel: 0.5,
        worst: "worst input".to_string(),
    };
    let list = formulas::check::findings(&[c], formulas::check::AGREE).expect("findings");
    findings::Report::new(list).to_json().expect("json")
}

fn build(args: &[&str]) -> (bool, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_review-card"))
        .args(args)
        .output()
        .expect("spawn");
    (
        o.status.success(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn the_cli_passes_a_formula_report_to_the_written_card() {
    let root = scratch("report");
    let base = tree(&root, "base", "G0 X1\n");
    let head_dir = tree(&root, "head", "G0 X2\n");
    let report_file = root.join("findings.json");
    std::fs::write(
        &report_file,
        report("spindle-speed-feed (n)", "tools::cutting::rpm_for"),
    )
    .expect("write");
    let out = root.join("cards");
    let (ok, stdout, stderr) = build(&[
        "build",
        "--pr",
        "1",
        "--head",
        HEAD,
        "--base",
        "b",
        "--base-dir",
        base.to_str().unwrap(),
        "--head-dir",
        head_dir.to_str().unwrap(),
        "--formula-findings",
        report_file.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert!(ok, "{stderr}");
    assert!(stdout.contains("formula-checks"), "{stdout}");
    let card = review_card::read(&review_card::card_dir(&out, 1, HEAD)).expect("read");
    let f = card
        .checks
        .iter()
        .find(|k| k.name == "formula-checks")
        .expect("check");
    assert_eq!(f.status, review_card::checks::CheckStatus::Fail);
    assert!(
        f.findings[0].contains("FORMULA-SPINDLE-SPEED"),
        "{:?}",
        f.findings
    );
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_missing_report_file_is_an_error() {
    let root = scratch("missing");
    let base = tree(&root, "base", "G0 X1\n");
    let head_dir = tree(&root, "head", "G0 X1\n");
    let out = root.join("cards");
    let missing = root.join("no-such-file.json");
    let (ok, _stdout, stderr) = build(&[
        "build",
        "--pr",
        "2",
        "--head",
        HEAD,
        "--base",
        "b",
        "--base-dir",
        base.to_str().unwrap(),
        "--head-dir",
        head_dir.to_str().unwrap(),
        "--formula-findings",
        missing.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert!(!ok, "a missing report must not build a card");
    assert!(stderr.contains(missing.to_str().unwrap()), "{stderr}");
    assert!(!out.join("pr-2").join(HEAD).join("card.json").exists());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn the_cli_marks_findings_against_the_base_report() {
    let root = scratch("base");
    let base = tree(&root, "base", "G0 X1\n");
    let head_dir = tree(&root, "head", "G0 X2\n");
    let head_report = root.join("head.json");
    let base_report = root.join("base.json");
    let one = report("spindle-speed-feed (n)", "tools::cutting::rpm_for");
    std::fs::write(&head_report, &one).expect("w");
    std::fs::write(&base_report, &one).expect("w");
    let out = root.join("cards");
    let (ok, _stdout, stderr) = build(&[
        "build",
        "--pr",
        "3",
        "--head",
        HEAD,
        "--base",
        "b",
        "--base-dir",
        base.to_str().unwrap(),
        "--head-dir",
        head_dir.to_str().unwrap(),
        "--formula-findings",
        head_report.to_str().unwrap(),
        "--formula-findings-base",
        base_report.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert!(ok, "{stderr}");
    let card = review_card::read(&review_card::card_dir(&out, 3, HEAD)).expect("read");
    let f = card
        .checks
        .iter()
        .find(|k| k.name == "formula-checks")
        .expect("check");
    assert_eq!(f.status, review_card::checks::CheckStatus::Pass, "{f:?}");
    assert!(
        f.findings[0].ends_with("[also at the base]"),
        "{:?}",
        f.findings
    );
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn an_unknown_flag_is_an_error_not_a_silently_dropped_value() {
    // The baseline flag was renamed from --formula-findings-main to
    // --formula-findings-base (CamCraftLabs#31, review S1/B1 round); the old
    // name must fail, not pass a report silently to nothing.
    let root = scratch("unknown");
    let base = tree(&root, "base", "G0 X1\n");
    let head_dir = tree(&root, "head", "G0 X2\n");
    let out = root.join("cards");
    let (ok, _stdout, stderr) = build(&[
        "build",
        "--pr",
        "4",
        "--head",
        HEAD,
        "--base",
        "b",
        "--base-dir",
        base.to_str().unwrap(),
        "--head-dir",
        head_dir.to_str().unwrap(),
        "--formula-findings-main",
        "any.json",
        "--out",
        out.to_str().unwrap(),
    ]);
    assert!(!ok, "the old flag name must be an error");
    assert!(
        stderr.contains("unknown --formula-findings-main"),
        "{stderr}"
    );
    assert!(!out.join("pr-4").join(HEAD).join("card.json").exists());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn the_cli_keeps_the_digest_inputs_beside_the_card() {
    // CamCraftLabs#180: the PR JSON, the diff, the collaborators and the
    // issues' labels go beside card.json as given, for the review queue.
    let root = scratch("digest");
    let base = tree(&root, "base", "G0 X1\n");
    let head_dir = tree(&root, "head", "G0 X1\n");
    let pr_json = format!(r#"{{"number":5,"headRefOid":"{HEAD}","title":"t","body":"x"}}"#);
    let inputs = [
        ("pr.json", pr_json.as_str()),
        ("pr.diff", "+gouge\n"),
        (
            "collaborators.json",
            "[{\"login\":\"a\",\"permissions\":{\"push\":true}}]\n[]",
        ),
        (
            "issues.json",
            "[{\"number\":9,\"labels\":[{\"name\":\"P2\"}]}]",
        ),
    ];
    for (name, text) in inputs {
        std::fs::write(root.join(format!("in-{name}")), text).expect("write");
    }
    let path = |name: &str| {
        root.join(format!("in-{name}"))
            .to_str()
            .unwrap()
            .to_string()
    };
    let out = root.join("cards");
    let common = [
        "build".to_string(),
        "--pr".into(),
        "5".into(),
        "--head".into(),
        HEAD.into(),
        "--base".into(),
        "b".into(),
        "--base-dir".into(),
        base.to_str().unwrap().into(),
        "--head-dir".into(),
        head_dir.to_str().unwrap().into(),
        "--out".into(),
        out.to_str().unwrap().into(),
    ];
    let mut args: Vec<String> = common.to_vec();
    for (flag, name) in [
        ("--pr-json", "pr.json"),
        ("--pr-diff", "pr.diff"),
        ("--collaborators", "collaborators.json"),
        ("--issues", "issues.json"),
    ] {
        args.push(flag.into());
        args.push(path(name));
    }
    let argv: Vec<&str> = args.iter().map(String::as_str).collect();
    let (ok, _, stderr) = build(&argv);
    assert!(ok, "{stderr}");
    let card = out.join("pr-5").join(HEAD);
    for (name, text) in inputs {
        assert_eq!(
            std::fs::read_to_string(card.join(name)).unwrap(),
            text,
            "{name}"
        );
    }
    // A diff without the PR JSON says nothing: refused, no card.
    let mut lone: Vec<String> = common.to_vec();
    lone[2] = "6".into();
    lone.extend(["--pr-diff".to_string(), path("pr.diff")]);
    let argv: Vec<&str> = lone.iter().map(String::as_str).collect();
    let (ok, _, stderr) = build(&argv);
    assert!(!ok && stderr.contains("need --pr-json"), "{stderr}");
    assert!(!out.join("pr-6").exists());
    std::fs::remove_dir_all(&root).unwrap();
}

/// A PR json with two marker reviews of `HEAD`: one by `collab`, one by
/// `outsider` (CamCraftLabs#179).
fn pr_json(root: &Path) -> PathBuf {
    let p = root.join("pr.json");
    let review = |who: &str| {
        format!(
            r#"{{"author":{{"login":"{who}"}},"state":"COMMENTED","submittedAt":"2026-12-06T08:00:00Z","body":"<!-- pr-reviewer: {HEAD} -->\nVerdict: clean"}}"#
        )
    };
    let json = format!(
        r#"{{"title":"t","headRefOid":"{HEAD}","reviews":[{},{}]}}"#,
        review("collab"),
        review("outsider")
    );
    std::fs::write(&p, json).expect("write");
    p
}

/// Runs `build` for PR `pr` over two identical trees, with `extra` flags.
fn build_with(root: &Path, pr: &str, extra: &[&str]) -> (bool, String, PathBuf) {
    let base = tree(root, "base", "G0 X1\n");
    let head_dir = tree(root, "head", "G0 X1\n");
    let out = root.join("cards");
    let (b, h, o) = (
        base.to_str().unwrap(),
        head_dir.to_str().unwrap(),
        out.to_str().unwrap(),
    );
    let mut args = vec![
        "build",
        "--pr",
        pr,
        "--head",
        HEAD,
        "--base",
        "b",
        "--base-dir",
        b,
        "--head-dir",
        h,
        "--out",
        o,
    ];
    args.extend_from_slice(extra);
    let (ok, _stdout, stderr) = build(&args);
    (ok, stderr, out)
}

#[test]
fn the_cli_checks_counted_reviews_against_the_collaborators_file() {
    let root = scratch("collab");
    let pr = pr_json(&root);
    // The shape of `gh api repos/<owner>/<repo>/collaborators --paginate`.
    let list = root.join("collaborators.json");
    std::fs::write(&list, r#"[{"login":"Collab","id":7}]"#).expect("write");
    let (p, l) = (pr.to_str().unwrap(), list.to_str().unwrap());
    let (ok, stderr, out) = build_with(&root, "5", &["--pr-json", p, "--collaborators", l]);
    assert!(ok, "{stderr}");
    let card = review_card::read(&review_card::card_dir(&out, 5, HEAD)).expect("read");
    let r = card.reviews.expect("reviews");
    assert!(r.collaborators_checked);
    assert_eq!(r.counted, 1);
    // Without the flag, both count and the card says it did not check.
    let (ok, stderr, out) = build_with(&root, "6", &["--pr-json", p]);
    assert!(ok, "{stderr}");
    let card = review_card::read(&review_card::card_dir(&out, 6, HEAD)).expect("read");
    let r = card.reviews.expect("reviews");
    assert!(!r.collaborators_checked);
    assert_eq!(r.counted, 2);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_bad_collaborators_file_or_one_without_pr_json_is_an_error() {
    let root = scratch("collab-bad");
    let pr = pr_json(&root);
    let empty = root.join("empty.json");
    std::fs::write(&empty, "[]").expect("write");
    let (p, e) = (pr.to_str().unwrap(), empty.to_str().unwrap());
    let (ok, stderr, out) = build_with(&root, "7", &["--pr-json", p, "--collaborators", e]);
    assert!(!ok, "an empty list must not build a card");
    assert!(stderr.contains("--collaborators"), "{stderr}");
    assert!(!out.join("pr-7").join(HEAD).join("card.json").exists());
    // A list with no PR json has no reviews to check.
    let list = root.join("list.json");
    std::fs::write(&list, r#"["collab"]"#).expect("write");
    let (ok, stderr, _) = build_with(&root, "8", &["--collaborators", list.to_str().unwrap()]);
    assert!(!ok, "--collaborators without --pr-json must fail");
    assert!(stderr.contains("needs --pr-json"), "{stderr}");
    std::fs::remove_dir_all(&root).unwrap();
}
