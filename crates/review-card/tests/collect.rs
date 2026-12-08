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
    })
    .unwrap();
    assert_eq!(card.risk, Risk::A);
    assert!(diffs.is_empty());
    assert_eq!(card.counts.total, 2); // the program and the golden
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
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
