//! Integration tests of the patch-id-check replay command (CamCraftLabs#117):
//! a case list over a fixture repository, and the counts of every verdict.

mod common;

use common::{rebase_scene, run_bin};

#[test]
fn replay_runs_a_case_list() {
    let s = rebase_scene();
    // A merge commit whose first parent is the base at the merge, as GitHub's.
    s.fx.checkout("main");
    s.fx.git(&["merge", "--no-ff", "-m", "Merge pull request #1", "pr"]);
    let merge = s.fx.head();
    let cases = s.fx.dir.join("cases.jsonl");
    std::fs::write(
        &cases,
        format!(
            "{{\"pr\": 1, \"merge\": \"{merge}\", \"old\": \"{old}\", \"new\": \"{new}\"}}\n",
            merge = merge,
            old = s.old,
            new = s.new
        ),
    )
    .unwrap();
    let (code, stdout, stderr) = run_bin(&[
        "replay",
        "--repo",
        s.fx.dir.to_str().unwrap(),
        "--cases",
        cases.to_str().unwrap(),
        "--out",
        s.fx.dir.join("out").to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("1 cases: 1 unchanged"));
    let results: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(s.fx.dir.join("out/results.json")).unwrap())
            .unwrap();
    assert_eq!(results[0]["verdict"], "unchanged");
    let table = std::fs::read_to_string(s.fx.dir.join("out/table.md")).unwrap();
    assert!(table.contains("| 1 | rewrite |"));
    assert!(table.contains("clean-head"));
}

#[test]
fn replay_counts_every_verdict() {
    let s = rebase_scene();
    s.fx.checkout("main");
    s.fx.git(&["merge", "--no-ff", "-m", "Merge pull request #2", "pr"]);
    let merge = s.fx.head();
    // A second transition on the same heads: added commits after the review.
    s.fx.checkout("pr");
    s.fx.write("w.txt", "w\n");
    let added = s.fx.commit("c3");
    let cases = s.fx.dir.join("cases.jsonl");
    std::fs::write(
        &cases,
        format!(
            "{{\"pr\": 2, \"merge\": \"{merge}\", \"old\": \"{old}\", \"new\": \"{new}\"}}\n\
             {{\"pr\": 2, \"merge\": \"{merge}\", \"old\": \"{new}\", \"new\": \"{added}\"}}\n",
            merge = merge,
            old = s.old,
            new = s.new,
            added = added
        ),
    )
    .unwrap();
    let (code, stdout, _) = run_bin(&[
        "replay",
        "--repo",
        s.fx.dir.to_str().unwrap(),
        "--cases",
        cases.to_str().unwrap(),
        "--out",
        s.fx.dir.join("out2").to_str().unwrap(),
    ]);
    assert_eq!(code, 0);
    assert!(stdout.contains("2 cases: 1 unchanged, 1 changed"));
}
