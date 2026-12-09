//! Merge commits in a PR's range (CamCraftLabs#117): a merge of the base
//! branch counts only when it is exactly the merge git builds by itself. An
//! amended merge, a resolved conflict or an octopus merge is a cannot-tell,
//! never an unchanged with a `clean-head` suggestion. Also the old-side empty
//! commit and `check --out` into a missing directory.

mod common;

use std::process::Command;

use common::{Fixture, run_bin};
use patch_id_check::report::Verdict;
use patch_id_check::{check, label};

/// main -> m1; pr -> c1 (old); main -> m2 (base); pr checked out.
fn refresh_scene(tag: &str) -> (Fixture, String, String) {
    let fx = Fixture::new(tag);
    fx.write("base.txt", "a\n");
    fx.commit("m1");
    fx.branch("pr");
    fx.write("x.txt", "x\n");
    fx.commit("c1");
    let old = fx.head();
    fx.checkout("main");
    fx.write("z.txt", "z\n");
    fx.commit("m2");
    let base = fx.head();
    fx.checkout("pr");
    (fx, old, base)
}

#[test]
fn plain_merge_of_main_is_unchanged() {
    let (fx, old, base) = refresh_scene("plain-merge");
    fx.git(&["merge", "--no-ff", "-m", "merge main", "main"]);
    let r = check::check(&fx.dir, &old, &fx.head(), &base).unwrap();
    assert_eq!(r.verdict, Verdict::Unchanged);
}

#[test]
fn amended_merge_is_cannot_tell() {
    let (fx, old, base) = refresh_scene("evil-merge");
    fx.git(&["merge", "--no-ff", "-m", "merge main", "main"]);
    // Unreviewed code slipped into the merge commit itself.
    fx.write("x.txt", "x\nEVIL unreviewed code\n");
    let new = fx.amend("merge main");
    let diff = fx.git(&["diff", &old, &new, "--", "x.txt"]);
    assert!(diff.contains("+EVIL"), "the fixture carries the new line");
    let r = check::check(&fx.dir, &old, &new, &base).unwrap();
    assert_eq!(r.verdict, Verdict::CannotTell, "{}", r.reason);
    assert!(r.reason.contains("not the merge git builds by itself"));
    let s = label::suggestion(&r);
    assert_eq!(s.suggested_label, None);
}

#[test]
fn amended_merge_already_reviewed_does_not_block() {
    // The amended merge sits in the reviewed head: the review covered it, and
    // the new head carries the same commit. Only the later plain refresh is
    // new, so the own diff is compared as usual.
    let (fx, _, _) = refresh_scene("reviewed-merge");
    fx.git(&["merge", "--no-ff", "-m", "merge main", "main"]);
    fx.write("x.txt", "x\nreviewed in the merge\n");
    let old = fx.amend("merge main");
    fx.checkout("main");
    fx.write("w.txt", "w\n");
    let base = fx.commit("m3");
    fx.checkout("pr");
    fx.git(&["merge", "--no-ff", "-m", "merge main again", "main"]);
    let r = check::check(&fx.dir, &old, &fx.head(), &base).unwrap();
    assert_eq!(r.verdict, Verdict::Unchanged, "{}", r.reason);
}

#[test]
fn conflict_resolved_merge_is_cannot_tell() {
    let fx = Fixture::new("conflict-merge");
    fx.write("base.txt", "a\n");
    fx.commit("m1");
    fx.branch("pr");
    fx.write("base.txt", "pr\n");
    fx.commit("c1");
    let old = fx.head();
    fx.checkout("main");
    fx.write("base.txt", "main\n");
    fx.commit("m2");
    let base = fx.head();
    fx.checkout("pr");
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(&fx.dir)
        .args(["merge", "--no-ff", "-m", "merge main", "main"]);
    Fixture::env(&mut cmd);
    let out = cmd.output().expect("git runs");
    assert!(!out.status.success(), "the fixture merge must conflict");
    fx.write("base.txt", "resolved by hand\n");
    let new = fx.commit("merge main");
    let r = check::check(&fx.dir, &old, &new, &base).unwrap();
    assert_eq!(r.verdict, Verdict::CannotTell, "{}", r.reason);
    assert!(r.reason.contains("not the merge git builds by itself"));
}

#[test]
fn octopus_merge_is_cannot_tell() {
    // `^2` is main (on the base); `^3` is a side branch the base does not
    // have, which a check of `^2` alone would let through.
    let (fx, old, base) = refresh_scene("octopus");
    fx.checkout("main~1");
    fx.branch("side");
    fx.write("s.txt", "s\n");
    fx.commit("s1");
    fx.checkout("pr");
    fx.git(&["merge", "--no-ff", "-m", "octopus", "main", "side"]);
    assert_eq!(
        fx.git(&["rev-list", "--parents", "-n", "1", "HEAD"])
            .split_whitespace()
            .count(),
        4
    );
    let r = check::check(&fx.dir, &old, &fx.head(), &base).unwrap();
    assert_eq!(r.verdict, Verdict::CannotTell, "{}", r.reason);
    assert!(r.reason.contains("3 parents"));
}

#[test]
fn empty_commit_on_the_old_side_is_cannot_tell() {
    let (fx, _, base) = refresh_scene("empty-old");
    fx.git(&["commit", "-q", "--allow-empty", "-m", "re-run CI"]);
    let old = fx.head();
    fx.write("y.txt", "y\n");
    let new = fx.commit("c2");
    let r = check::check(&fx.dir, &old, &new, &base).unwrap();
    assert_eq!(r.verdict, Verdict::CannotTell);
    assert!(r.reason.contains("empty diff"));
}

#[test]
fn check_out_creates_a_missing_directory() {
    let (fx, old, base) = refresh_scene("out-dir");
    fx.git(&["merge", "--no-ff", "-m", "merge main", "main"]);
    let new = fx.head();
    let out = fx.dir.join("scratch").join("patch-id-check").join("s.json");
    let (code, _, stderr) = run_bin(&[
        "check",
        "--repo",
        fx.dir.to_str().unwrap(),
        "--old",
        &old,
        "--new",
        &new,
        "--base",
        &base,
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(out.is_file());
}
