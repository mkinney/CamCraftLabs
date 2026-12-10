//! The queue gives the same mark, wait reasons and lines as the real
//! `coor digest` (CamCraftLabs#180, done-means item 1). The cases under
//! tests/fixtures/digest are pull requests in the JSON of `gh pr view`, with
//! their diffs, the collaborators and the linked issues' labels; their review
//! texts include the 34 real review texts of NeoTech/agent-swarm
//! schema/digest-review-cases.json. `coor-digest.txt` is what the real `coor
//! digest` (NeoTech/agent-swarm 3081f9d0) printed over the same files, read
//! through its COOR_GH setting (scripts/digest-cases/record.sh). This test
//! runs the port over the same files and compares every PR block, the order,
//! the PRs that are not listed and the notes.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use review_tui::digest::render::{entry_block, order_key};
use review_tui::digest::stored::{Inputs, Queue, judge};
use review_tui::digest::{Entry, camcraft};
use review_tui::post::REPO;

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/digest")
}

fn read(name: &str) -> Option<String> {
    std::fs::read_to_string(dir().join(name)).ok()
}

/// Every case: its number and its queue state by the port.
fn judged() -> Vec<(u64, Queue)> {
    let rules = camcraft().expect("rules");
    let collaborators = read("collaborators.json").expect("collaborators");
    let issues = read("issues.json");
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir()).expect("fixtures").flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let Some(n) = name
            .strip_prefix("pr-")
            .and_then(|s| s.strip_suffix(".json"))
        else {
            continue;
        };
        let n: u64 = n.parse().expect("number");
        let pr_json = read(&name).expect("pr json");
        let diff = read(&format!("pr-{n}.diff"));
        let inp = Inputs {
            pr_json: &pr_json,
            diff: diff.as_deref(),
            collaborators: &collaborators,
            issues: issues.as_deref(),
        };
        out.push((n, judge(&inp, &rules, REPO).expect("judge")));
    }
    out.sort_by_key(|(n, _)| *n);
    out
}

/// coor's output: the date of its run, its PR blocks in order, its notes
/// and the count of PRs with a merge decision.
fn coor() -> (String, Vec<String>, Vec<String>, usize) {
    let text = read("coor-digest.txt").expect("coor-digest.txt");
    let mut parts = text.split("\n\n");
    let head = parts.next().expect("header");
    let date = head
        .split(" at ")
        .nth(1)
        .and_then(|s| s.get(..10))
        .expect("date")
        .to_string();
    let notes = head
        .lines()
        .filter_map(|l| l.strip_prefix("note: "))
        .map(str::to_string)
        .collect();
    let merged = head
        .lines()
        .find_map(|l| l.strip_suffix(" more PRs have a Maintainer: line with a merge decision for their head and are not listed."))
        .map_or(0, |n| n.parse().expect("count"));
    let blocks = parts
        .map(|b| format!("{}\n", b.trim_end_matches('\n')))
        .collect();
    (date, blocks, notes, merged)
}

fn number_of(block: &str) -> u64 {
    block
        .split('#')
        .nth(1)
        .and_then(|s| s.split(' ').next())
        .and_then(|s| s.parse().ok())
        .expect("PR number")
}

#[test]
fn the_port_prints_what_coor_digest_printed() {
    let (date, want, want_notes, want_merged) = coor();
    assert!(want.len() >= 50, "{} blocks", want.len());
    let cases = judged();
    let mut waiting: Vec<&Entry> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    for (_, q) in &cases {
        if let Queue::Waits { entry, notes: n } = q {
            waiting.push(entry);
            notes.extend(n.iter().cloned());
        }
    }
    waiting.sort_by_key(|e| order_key(e));
    let got: Vec<String> = waiting.iter().map(|e| entry_block(e, &date)).collect();
    // The same PRs in the same order, then each block line for line: the
    // mark, the priority, the reasons, the counted reviews, the old heads,
    // the merge and CI state, his word, the missing conditions and the line.
    let order = |v: &[String]| v.iter().map(|b| number_of(b)).collect::<Vec<_>>();
    assert_eq!(order(&got), order(&want));
    for (g, w) in got.iter().zip(&want) {
        assert_eq!(g, w);
    }
    notes.sort();
    notes.dedup();
    let mut want_notes = want_notes;
    want_notes.sort();
    assert_eq!(notes, want_notes);
    // The PRs coor did not list leave the queue, for coor's reasons.
    let listed: BTreeSet<u64> = want.iter().map(|b| number_of(b)).collect();
    let left: Vec<(u64, &str)> = cases
        .iter()
        .filter_map(|(n, q)| match q {
            Queue::Leaves(why) => Some((*n, why.as_str())),
            _ => None,
        })
        .collect();
    let all: BTreeSet<u64> = cases.iter().map(|(n, _)| *n).collect();
    let unlisted: BTreeSet<u64> = all.difference(&listed).copied().collect();
    assert_eq!(
        left.iter().map(|(n, _)| *n).collect::<BTreeSet<_>>(),
        unlisted
    );
    let merged = left
        .iter()
        .filter(|(_, why)| why.contains("merge decision"))
        .count();
    assert_eq!(merged, want_merged);
    assert!(cases.iter().all(|(_, q)| !matches!(q, Queue::Unread(_))));
}

#[test]
fn the_cases_cover_every_reason_and_every_missing_condition() {
    let (_, want, _, _) = coor();
    let text = want.concat();
    for reason in [
        "waits: P1",
        "safety-path",
        "safety-word",
        "safety (diff not read)",
        "maintainer-path",
        "outside",
        "process",
        "needs-maintainer",
        "held-for-merge",
    ] {
        assert!(text.contains(reason), "no case waits by {reason}");
    }
    for missing in [
        "change request open",
        "findings unreadable",
        "1 BLOCKER, 0 SHOULD-FIX",
        "0 BLOCKER, 2 SHOULD-FIX",
        "not built - maintainer look",
        "conflicting",
        "· not reviewed: unknown",
        "reviews 0/1",
        "reviews 1/2",
        "label needs-rework",
        "CI fail",
        "CI pending",
        "reviewed at old head",
        "line is for old head",
        "his word for this head (not a merge decision)",
    ] {
        assert!(text.contains(missing), "no case shows {missing}");
    }
    assert!(text.contains("REVIEWED #"));
}
