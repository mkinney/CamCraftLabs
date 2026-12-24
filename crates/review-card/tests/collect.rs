//! scripts/collect.sh against a throwaway git repo and a stub `camcraft-cli`,
//! then the card over the two output trees (CamCraftLabs#31). No CamCraft code.

use std::path::{Path, PathBuf};
use std::process::Command;

use review_card::card::{Status, read_tree};
use review_card::{Inputs, Risk, build};

fn sh(dir: &Path, prog: &str, args: &[&str]) {
    let st = Command::new(prog)
        .args(args)
        .current_dir(dir)
        .status()
        .expect("spawn");
    assert!(st.success(), "{prog} {args:?}");
}

fn git(dir: &Path, args: &[&str]) {
    let mut a = vec!["-c", "user.name=t", "-c", "user.email=t@example.invalid"];
    a.extend_from_slice(args);
    sh(dir, "git", &a);
}

fn write(p: &Path, text: &str) {
    std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
    std::fs::write(p, text).expect("write");
}

/// A stub that posts `<case dir name>.nc` with the text of `$STUB_TEXT`, or
/// refuses when the case says `expect = "refusal"`.
const STUB: &str = r#"#!/bin/sh
name=$(basename "$(pwd)")
if grep -q refusal case.toml; then
  echo "log line" >&2
  echo "camcraft-cli: post blocked - $STUB_TEXT" >&2
  exit 1
fi
printf '%s\n' "$STUB_TEXT" > "$name.nc"
"#;

fn collect(repo: &Path, rf: &str, cli: &Path, out: &Path, text: &str) {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/collect.sh");
    let st = Command::new("bash")
        .args([script, repo.to_str().unwrap(), rf, cli.to_str().unwrap()])
        .arg(out)
        .env("STUB_TEXT", text)
        .status()
        .expect("spawn");
    assert!(st.success());
}

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("review-card-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("mkdir");
    d
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn collect_then_card_over_two_revisions() {
    let root = scratch("collect");
    let repo = root.join("repo");
    sh(&root, "git", &["init", "-q", repo.to_str().unwrap()]);
    let cat = repo.join("examples/catalog/2d");
    write(&cat.join("slots/build.camscript"), "// x\n");
    write(&cat.join("slots/case.toml"), "expect = \"post\"\n");
    write(&cat.join("slots/slots.nc"), "stale committed program\n");
    write(&cat.join("drill/build.camscript"), "// x\n");
    write(&cat.join("drill/case.toml"), "expect = \"refusal\"\n");
    write(&repo.join("crates/app/tests/golden/a.cl"), "START 0 0 0\n");
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "base"]);
    git(&repo, &["tag", "ref-base"]);
    write(&repo.join("crates/app/tests/golden/a.cl"), "START 0 0 1\n");
    git(&repo, &["commit", "-q", "-am", "head"]);
    git(&repo, &["tag", "ref-head"]);

    let cli = root.join("camcraft-cli");
    write(&cli, STUB);
    sh(&root, "chmod", &["+x", cli.to_str().unwrap()]);

    let (b, h) = (root.join("base-out"), root.join("head-out"));
    collect(&repo, "ref-base", &cli, &b, "G0 X1");
    collect(&repo, "ref-head", &cli, &h, "G0 X2");

    let slots = std::fs::read_to_string(b.join("examples/catalog/2d/slots/slots.nc")).unwrap();
    assert_eq!(
        slots, "G0 X1\n",
        "the committed program must not leak through"
    );
    let refusal = std::fs::read_to_string(b.join("examples/catalog/2d/drill/refusal.txt")).unwrap();
    assert_eq!(refusal, "post blocked - G0 X1\n");
    // The card's lint reads the machine of the case (CamCraftLabs#1167).
    let case = std::fs::read_to_string(b.join("examples/catalog/2d/slots/case.toml")).unwrap();
    assert_eq!(case, "expect = \"post\"\n");

    let (bt, ht) = (read_tree(&b).unwrap(), read_tree(&h).unwrap());
    let head = "0123456789abcdef0123456789abcdef01234567";
    let (card, _) = build(&Inputs {
        pr: 1,
        head,
        base: "base",
        base_tree: &bt,
        head_tree: &ht,
        pr_json: None,
        lint: None,
        formula_findings: None,
        formula_findings_base: None,
        collaborators: None,
        clcheck_report: None,
    })
    .unwrap();
    assert_eq!(card.risk, Risk::B);
    let status = |p: &str| {
        card.outputs
            .iter()
            .find(|o| o.path.ends_with(p))
            .unwrap()
            .status
    };
    assert_eq!(status("slots/slots.nc"), Status::Changed);
    assert_eq!(status("drill/refusal.txt"), Status::Changed);
    assert_eq!(status("golden/a.cl"), Status::Changed);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn same_revision_twice_is_class_a() {
    let root = scratch("same");
    let repo = root.join("repo");
    sh(&root, "git", &["init", "-q", repo.to_str().unwrap()]);
    let case = repo.join("examples/catalog/2d/slots");
    write(&case.join("build.camscript"), "// x\n");
    write(&case.join("case.toml"), "expect = \"post\"\n");
    write(&repo.join("crates/app/tests/golden/a.cl"), "START 0 0 0\n");
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "one"]);
    let cli = root.join("camcraft-cli");
    write(&cli, STUB);
    sh(&root, "chmod", &["+x", cli.to_str().unwrap()]);
    let (a, b) = (root.join("a"), root.join("b"));
    collect(&repo, "HEAD", &cli, &a, "G0 X1");
    collect(&repo, "HEAD", &cli, &b, "G0 X1");
    let (at, bt) = (read_tree(&a).unwrap(), read_tree(&b).unwrap());
    let head = "0123456789abcdef0123456789abcdef01234567";
    let (card, diffs) = build(&Inputs {
        pr: 2,
        head,
        base: "x",
        base_tree: &at,
        head_tree: &bt,
        pr_json: None,
        lint: None,
        formula_findings: None,
        formula_findings_base: None,
        collaborators: None,
        clcheck_report: None,
    })
    .unwrap();
    assert_eq!(card.risk, Risk::A);
    assert!(diffs.is_empty());
    assert_eq!(card.counts.total, 2); // the program and the golden
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn an_empty_catalog_is_an_error_not_class_a() {
    let root = scratch("empty");
    let repo = root.join("repo");
    sh(&root, "git", &["init", "-q", repo.to_str().unwrap()]);
    write(&repo.join("crates/app/tests/golden/a.cl"), "START 0 0 0\n");
    write(&repo.join("examples/catalog/README.md"), "no cases\n");
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "one"]);
    let cli = root.join("camcraft-cli");
    write(&cli, STUB);
    let out = root.join("out");
    let st = Command::new("bash")
        .args([
            concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/collect.sh"),
            repo.to_str().unwrap(),
            "HEAD",
            cli.to_str().unwrap(),
        ])
        .arg(&out)
        .status()
        .unwrap();
    assert_eq!(st.code(), Some(1));
    std::fs::remove_dir_all(&root).unwrap();
}

/// Runs a command and returns its stdout, trimmed; fails the test on error.
fn out(dir: &Path, prog: &str, args: &[&str]) -> String {
    let o = Command::new(prog)
        .args(args)
        .current_dir(dir)
        .output()
        .expect("spawn");
    assert!(
        o.status.success(),
        "{prog} {args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

/// The B1 rule of record-set.sh pinned (CamCraftLabs#31): a head that is
/// behind main and changes no output of its own is class A when the card is
/// built over the merge-base of main and the head, and would wrongly be
/// class B over main itself (main's own additions would show as removed).
#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn a_stale_head_with_no_own_change_is_class_a_at_its_merge_base() {
    let root = scratch("stale");
    let repo = root.join("repo");
    sh(&root, "git", &["init", "-q", repo.to_str().unwrap()]);
    let case = repo.join("examples/catalog/2d/slots");
    write(&case.join("build.camscript"), "// x\n");
    write(&case.join("case.toml"), "expect = \"post\"\n");
    write(&repo.join("crates/app/tests/golden/a.cl"), "START 0 0 0\n");
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "branch point"]);
    git(&repo, &["tag", "ref-branch"]);
    // main moves on after the branch point: it adds a golden the head lacks.
    write(&repo.join("crates/app/tests/golden/b.cl"), "START 0 0 1\n");
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "main adds a golden"]);
    git(&repo, &["tag", "ref-main"]);
    // the head branches from the branch point and changes only a doc.
    let rp = repo.to_str().unwrap();
    sh(
        &root,
        "git",
        &["-C", rp, "checkout", "-q", "ref-branch", "-b", "topic"],
    );
    write(&repo.join("README-head.md"), "docs only\n");
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "docs only"]);
    git(&repo, &["tag", "ref-head"]);
    sh(&root, "git", &["-C", rp, "checkout", "-q", "ref-main"]);

    let branch = out(&root, "git", &["-C", rp, "rev-parse", "ref-branch"]);
    let merge_base = out(
        &root,
        "git",
        &["-C", rp, "merge-base", "ref-main", "ref-head"],
    );
    assert_eq!(merge_base, branch, "the branch point is the merge-base");

    let cli = root.join("camcraft-cli");
    write(&cli, STUB);
    sh(&root, "chmod", &["+x", cli.to_str().unwrap()]);
    // The same posted program on every side: no output change anywhere.
    let (mb, hd, mn) = (root.join("mb"), root.join("hd"), root.join("mn"));
    collect(&repo, "ref-branch", &cli, &mb, "G0 X1");
    collect(&repo, "ref-head", &cli, &hd, "G0 X1");
    collect(&repo, "ref-main", &cli, &mn, "G0 X1");
    let (mbt, hdt, mnt) = (
        read_tree(&mb).unwrap(),
        read_tree(&hd).unwrap(),
        read_tree(&mn).unwrap(),
    );
    let head = "0123456789abcdef0123456789abcdef01234567";
    // over the merge-base: the PR's own change is nothing, so class A.
    let (card, _) = build(&Inputs {
        pr: 3,
        head,
        base: "merge-base",
        base_tree: &mbt,
        head_tree: &hdt,
        pr_json: None,
        lint: None,
        formula_findings: None,
        formula_findings_base: None,
        collaborators: None,
        clcheck_report: None,
    })
    .unwrap();
    assert_eq!(card.risk, Risk::A);
    // over main itself: main's golden shows as removed by the head, class B —
    // the wrong evidence record-set.sh used to post before the merge-base rule.
    let (card, _) = build(&Inputs {
        pr: 4,
        head,
        base: "main",
        base_tree: &mnt,
        head_tree: &hdt,
        pr_json: None,
        lint: None,
        formula_findings: None,
        formula_findings_base: None,
        collaborators: None,
        clcheck_report: None,
    })
    .unwrap();
    assert_eq!(card.risk, Risk::B);
    assert!(
        card.outputs
            .iter()
            .any(|o| o.path.ends_with("b.cl") && o.status == Status::Removed),
        "{:?}",
        card.outputs
    );
    std::fs::remove_dir_all(&root).unwrap();
}
