//! Integration tests of the patch-id-check command and library: a fixture
//! repository for every answer of CamCraftLabs#117 and the label file. git
//! builds the fixtures and answers as the oracle; the tool only reads. The
//! replay tests live in `tests/replay.rs`.

mod common;

use common::{Fixture, git_in, rebase_scene, run_bin};
use patch_id_check::check;
use patch_id_check::report::{Transition, Verdict};

#[test]
fn clean_rebase_is_unchanged() {
    let s = rebase_scene();
    let r = check::check(&s.fx.dir, &s.old, &s.new, &s.base).unwrap();
    assert_eq!(r.verdict, Verdict::Unchanged);
    assert_eq!(r.transition, Some(Transition::Rewrite));
    assert_eq!(r.commits_old.len(), 2);
    assert_eq!(r.commits_new.len(), 2);
    // The oracle: git's own patch-id on each commit's diff, and git's own
    // range-diff on the two ranges.
    for c in r.commits_old.iter().chain(r.commits_new.iter()) {
        assert_eq!(c.patch_id, s.fx.oracle_patch_id(&c.sha));
    }
    let rd = git_in(
        &s.fx.dir,
        &[
            "range-diff",
            "--no-color",
            &format!("{}..{}", r.fork_old, r.old_head),
            &format!("{}..{}", r.fork_new, r.new_head),
        ],
    );
    let marks: Vec<String> = rd
        .lines()
        .filter(|l| !l.starts_with(' '))
        .map(|l| l.split_whitespace().nth(2).unwrap_or("?").to_string())
        .collect();
    assert_eq!(marks, vec!["="; 2]);
    assert!(r.reason.contains("rewritten"));
}

#[test]
fn rebase_of_ten_commits_is_unchanged() {
    // Ten own commits on each side: git pads the range-diff counter to two
    // digits, so every line starts with a space. The replay of
    // CamCraftLabs#117 found this: a 23-commit range parsed as no line at
    // all, and the check answered changed on equal patch-ids.
    let fx = Fixture::new("ten");
    fx.write("base.txt", "a\n");
    fx.commit("m1");
    fx.branch("pr");
    for i in 0..10 {
        fx.write(&format!("f{i}.txt"), &format!("line{i}\n"));
        fx.commit(&format!("c{i}"));
    }
    let old = fx.head();
    fx.checkout("main");
    fx.write("z.txt", "z\n");
    fx.commit("m2");
    let base = fx.head();
    fx.checkout("pr");
    fx.rebase("main");
    let new = fx.head();
    let r = check::check(&fx.dir, &old, &new, &base).unwrap();
    assert_eq!(r.verdict, Verdict::Unchanged);
    assert_eq!(r.range_diff.len(), 10);
    assert!(r.range_diff.iter().all(|l| l.mark == "="));
    assert!(r.reason.contains("rewritten"));
}

#[test]
fn merge_refresh_is_unchanged() {
    let fx = Fixture::new("refresh");
    fx.write("base.txt", "a\n");
    fx.commit("m1");
    fx.branch("pr");
    fx.write("x.txt", "x\n");
    fx.commit("c1");
    fx.write("y.txt", "y\n");
    fx.commit("c2");
    let old = fx.head();
    fx.checkout("main");
    fx.write("z.txt", "z\n");
    fx.commit("m2");
    let base = fx.head();
    fx.checkout("pr");
    fx.git(&["merge", "--no-ff", "-m", "merge main into pr", "main"]);
    let new = fx.head();
    let r = check::check(&fx.dir, &old, &new, &base).unwrap();
    assert_eq!(r.verdict, Verdict::Unchanged);
    assert_eq!(r.transition, Some(Transition::Forward));
    assert_eq!(r.commits_new.len(), 2);
    assert!(r.reason.contains("moved forward"));
}

#[test]
fn added_commits_are_changed() {
    let fx = Fixture::new("added");
    fx.write("base.txt", "a\n");
    fx.commit("m1");
    let base = fx.head();
    fx.branch("pr");
    fx.write("x.txt", "x\n");
    fx.commit("c1");
    fx.write("y.txt", "y\n");
    fx.commit("c2");
    let old = fx.head();
    fx.write("w.txt", "w\n");
    let new = fx.commit("c3 after the review");
    let r = check::check(&fx.dir, &old, &new, &base).unwrap();
    assert_eq!(r.verdict, Verdict::Changed);
    assert_eq!(r.transition, Some(Transition::Forward));
    assert!(r.reason.contains("differ") || r.reason.contains("changed"));
}

#[test]
fn added_commits_with_nine_char_shas_are_changed() {
    // CamCraft's repositories abbreviate shas to nine characters, and git
    // pads the `-------` placeholder of a `>` or `<` line to the sha width.
    // The replay of CamCraftLabs#117 found this: every `>` and `<` line of
    // such a repository parsed as none.
    let fx = Fixture::new("abbrev9");
    fx.git(&["config", "core.abbrev", "9"]);
    fx.write("base.txt", "a\n");
    fx.commit("m1");
    let base = fx.head();
    fx.branch("pr");
    fx.write("x.txt", "x\n");
    fx.commit("c1");
    let old = fx.head();
    fx.write("y.txt", "y\n");
    let new = fx.commit("c2 after the review");
    let r = check::check(&fx.dir, &old, &new, &base).unwrap();
    assert_eq!(r.verdict, Verdict::Changed);
    let marks: Vec<&str> = r.range_diff.iter().map(|l| l.mark.as_str()).collect();
    assert_eq!(marks, vec!["=", ">"]);
}

#[test]
fn amended_commit_is_changed() {
    let s = rebase_scene();
    s.fx.write("y.txt", "y changed\n");
    let new = s.fx.amend("c2");
    let r = check::check(&s.fx.dir, &s.old, &new, &s.base).unwrap();
    assert_eq!(r.verdict, Verdict::Changed);
    assert_eq!(r.patch_ids_equal, Some(false));
    // git pairs range-diff commits by patch-id, and the amended commit has a
    // new one, so it does not pair with the old commit: git shows one dropped
    // (`<`) and one added (`>`) commit rather than a changed (`!`) pair.
    let mut marks: Vec<&str> = r.range_diff.iter().map(|l| l.mark.as_str()).collect();
    marks.sort_unstable();
    assert_eq!(marks, vec!["<", "=", ">"]);
    assert!(r.reason.contains("dropped"));
}

#[test]
fn whitespace_only_change_is_changed() {
    let fx = Fixture::new("bang");
    fx.write("a.txt", "l1\nl2\nl3\nl4\nl5\n");
    fx.commit("m1");
    fx.branch("pr");
    fx.write("a.txt", "l1\nl2\nTHREE\nl4\nl5\n");
    fx.commit("c1");
    let old = fx.head();
    fx.checkout("main");
    fx.write("b.txt", "z\n");
    fx.commit("m2");
    let base = fx.head();
    fx.checkout("pr");
    fx.rebase("main");
    // The same change with another trailing space: patch-id ignores the
    // whitespace, so the fingerprints stay equal, but range-diff pairs the
    // two commits and marks the pair `!`.
    fx.write("a.txt", "l1\nl2\nTHREE \nl4\nl5\n");
    let new = fx.amend("c1");
    let r = check::check(&fx.dir, &old, &new, &base).unwrap();
    assert_eq!(r.verdict, Verdict::Changed);
    assert_eq!(r.patch_ids_equal, Some(true));
    assert!(r.range_diff.iter().any(|l| l.mark == "!"));
    assert!(r.reason.contains("changed (`!`)"));
}

#[test]
fn rebase_with_changed_content_is_changed() {
    let fx = Fixture::new("rebase-change");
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
    fx.rebase("main");
    // The rebase resolved c1 differently: same place in history, other content.
    fx.write("x.txt", "x different\n");
    let new = fx.amend("c1");
    let r = check::check(&fx.dir, &old, &new, &base).unwrap();
    assert_eq!(r.verdict, Verdict::Changed);
}

#[test]
fn changed_binary_content_is_changed() {
    // Without the --binary flag both patches read "Binary files differ" and
    // the check would call the two heads unchanged; this test pins --binary.
    let fx = Fixture::new("binary");
    fx.write("base.txt", "a\n");
    fx.commit("m1");
    fx.branch("pr");
    fx.write_bytes("blob.bin", &[0, 1, 2, 3]);
    fx.commit("c1 bin");
    let old = fx.head();
    fx.checkout("main");
    fx.write("z.txt", "z\n");
    fx.commit("m2");
    let base = fx.head();
    fx.checkout("pr");
    fx.rebase("main");
    fx.write_bytes("blob.bin", &[0, 1, 2, 9]);
    let new = fx.amend("c1 bin");
    let r = check::check(&fx.dir, &old, &new, &base).unwrap();
    assert_eq!(r.verdict, Verdict::Changed);
}

#[test]
fn side_branch_merge_is_cannot_tell() {
    let fx = Fixture::new("sidemerge");
    fx.write("base.txt", "a\n");
    fx.commit("m1");
    fx.branch("pr");
    fx.write("x.txt", "x\n");
    fx.commit("c1");
    fx.branch("side");
    fx.write("s.txt", "s\n");
    fx.commit("s1");
    fx.checkout("pr");
    fx.git(&["merge", "--no-ff", "-m", "merge side", "side"]);
    let new = fx.head();
    fx.checkout("main");
    fx.write("z.txt", "z\n");
    fx.commit("m2");
    let r = check::check(&fx.dir, &new, &new, &fx.head()).unwrap();
    assert_eq!(r.verdict, Verdict::CannotTell);
    assert!(r.reason.contains("merge commit"));
}

#[test]
fn missing_head_is_cannot_tell() {
    let s = rebase_scene();
    let r = check::check(
        &s.fx.dir,
        "0000000000000000000000000000000000000000",
        &s.new,
        &s.base,
    )
    .unwrap();
    assert_eq!(r.verdict, Verdict::CannotTell);
    assert!(r.reason.contains("old head"));
}

#[test]
fn head_on_the_base_is_cannot_tell() {
    let s = rebase_scene();
    let r = check::check(&s.fx.dir, &s.base, &s.new, &s.base).unwrap();
    assert_eq!(r.verdict, Verdict::CannotTell);
    assert!(r.reason.contains("no own commits"));
}

#[test]
fn same_head_is_unchanged() {
    let s = rebase_scene();
    let r = check::check(&s.fx.dir, &s.old, &s.old, &s.base).unwrap();
    assert_eq!(r.verdict, Verdict::Unchanged);
}

#[test]
fn check_writes_the_label_file() {
    let s = rebase_scene();
    let out = s.fx.dir.join("suggestion.json");
    let (code, stdout, stderr) = run_bin(&[
        "check",
        "--repo",
        s.fx.dir.to_str().unwrap(),
        "--old",
        &s.old,
        "--new",
        &s.new,
        "--base",
        &s.base,
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("verdict: unchanged"));
    assert!(stdout.contains("clean-head"));
    let text = std::fs::read_to_string(&out).expect("the file exists");
    let v: serde_json::Value = serde_json::from_str(&text).expect("valid JSON");
    assert_eq!(v["tool"], "patch-id-check");
    assert_eq!(v["schema"], 1);
    assert_eq!(v["verdict"], "unchanged");
    assert_eq!(v["suggested_label"], "clean-head");
    assert_eq!(v["report"]["commits_old"].as_array().unwrap().len(), 2);
    assert_eq!(v["report"]["transition"], "rewrite");
}

#[test]
fn check_exit_codes() {
    // A path that is not a git repository is an error, exit 2.
    let (code, _, stderr) = run_bin(&[
        "check",
        "--repo",
        "/nonexistent-q117",
        "--old",
        "a",
        "--new",
        "b",
        "--base",
        "c",
    ]);
    assert_eq!(code, 2);
    assert!(stderr.contains("not a readable git repository"));
    // No subcommand is the usage, exit 2.
    let (code, _, stderr) = run_bin(&[]);
    assert_eq!(code, 2);
    assert!(stderr.contains("usage:"));
}
