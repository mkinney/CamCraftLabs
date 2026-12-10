//! The review queue by the digest rules (CamCraftLabs#180), driven over cards
//! that `review-card build` wrote with the digest inputs of the conformance
//! cases (tests/fixtures/digest) beside them: a PR that does not wait leaves
//! the queue, the TUI shows the mark and the wait reasons, and a card without
//! the inputs stays in the queue, unread.

use std::path::{Path, PathBuf};

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode;
use review_card::card::Tree;
use review_card::{Inputs, build, card_dir, write};
use review_tui::app::{App, Mode, load, load_with};
use review_tui::digest::rules::{CAMCRAFT_RULES, parse};
use review_tui::digest::{Queue, judge_card};
use review_tui::post::{REPO, parse_iso};
use review_tui::ui::draw;

const P: &str = "examples/catalog/2d/slots/slots.nc";

fn cases() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/digest")
}

fn case_head(pr: u64) -> String {
    let text = std::fs::read_to_string(cases().join(format!("pr-{pr}.json"))).expect("case");
    let v: serde_json::Value = serde_json::from_str(&text).expect("json");
    v["headRefOid"].as_str().expect("head").to_string()
}

/// One class A card for each case PR, with the case's digest inputs beside
/// it; PR 99 is a card of the #31 kind, without them.
fn cache(tag: &str, prs: &[u64]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("review-tui-digest-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let tree: Tree = [(P.to_string(), "G0 X1\n".to_string())].into();
    for &pr in prs.iter().chain([99].iter()) {
        let head = if pr == 99 {
            "9".repeat(40)
        } else {
            case_head(pr)
        };
        let json = if pr == 99 {
            r#"{"title":"old card","author":{"login":"dev-a"},"createdAt":"2026-12-09T23:00:00Z"}"#
                .to_string()
        } else {
            std::fs::read_to_string(cases().join(format!("pr-{pr}.json"))).expect("case")
        };
        let (c, diffs) = build(&Inputs {
            pr,
            head: &head,
            base: "b",
            base_tree: &tree,
            head_tree: &tree,
            pr_json: Some(&json),
            lint: None,
            formula_findings: None,
            formula_findings_base: None,
            collaborators: None,
            clcheck_report: None,
        })
        .expect("build");
        let d = card_dir(&dir, pr, &head);
        write(&d, &c, &diffs).expect("write");
        if pr == 99 {
            continue;
        }
        std::fs::write(d.join("pr.json"), &json).expect("pr.json");
        for (from, to) in [
            (format!("pr-{pr}.diff"), "pr.diff"),
            ("collaborators.json".to_string(), "collaborators.json"),
            ("issues.json".to_string(), "issues.json"),
        ] {
            if let Ok(t) = std::fs::read_to_string(cases().join(from)) {
                std::fs::write(d.join(to), t).expect("copy");
            }
        }
    }
    dir
}

fn app(dir: &Path) -> App {
    let now = parse_iso("2026-12-10T12:00:00Z").expect("time");
    App::new(load(dir).expect("load").0, now, "2026-12-10".to_string())
}

fn screen(app: &App) -> String {
    let mut t = Terminal::new(TestBackend::new(200, 30)).expect("term");
    t.draw(|f| draw(f, app)).expect("draw");
    let buf = t.backend().buffer().clone();
    buf.content()
        .chunks(200)
        .map(|r| r.iter().map(|c| c.symbol()).collect::<String>() + "\n")
        .collect()
}

#[test]
fn a_pr_that_does_not_wait_leaves_the_queue() {
    // 201: no wait reason. 207: his merge decision for the head. 215: draft.
    let dir = cache("leave", &[201, 202, 207, 212, 215, 216]);
    let a = app(&dir);
    let prs: Vec<u64> = a.visible().iter().map(|e| e.card.pr).collect();
    // REVIEWED first (202), then the waiting PRs without a priority, oldest
    // first (216 is from 12-01, 212 from 12-06). The card without digest
    // inputs (99, 12-09) has no mark: it sorts as a waiting PR without one.
    assert_eq!(prs, vec![202, 216, 212, 99]);
    let left: Vec<u64> = a.left.iter().map(|(n, _)| *n).collect();
    assert_eq!(left, vec![201, 207, 215]);
    assert!(a.left[1].1.contains("merge decision"), "{:?}", a.left);
    let s = screen(&a);
    assert!(s.contains("3 left: they do not wait"), "{s}");
    assert!(s.contains("REVIEWED P3 rev 1/1 waits: safety-path"), "{s}");
    // A head with no check is not a pass (the digest's "CI unknown").
    assert!(s.contains("#216     9d ci none"), "{s}");
    assert!(
        s.contains("wait     P- rev 0/1 waits: safety (diff not read)"),
        "{s}"
    );
    assert!(s.contains("unread   rev 0"), "{s}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_card_shows_the_digest_lines_and_the_prefilled_line() {
    let dir = cache("detail", &[212]);
    let mut a = app(&dir);
    assert_eq!(a.visible()[0].card.pr, 212);
    a.key(KeyCode::Enter);
    assert_eq!(a.mode, Mode::Detail);
    let s = screen(&a);
    assert!(s.contains("wait     #212 P- dev-a"), "{s}");
    assert!(s.contains("not reviewed: change request open"), "{s}");
    assert!(
        s.contains(&format!("Maintainer: #212 · {}", case_head(212))),
        "{s}"
    );
    assert!(
        s.contains("<decision> · \"<his words>\" · 2026-12-10"),
        "{s}"
    );
    // The card without the inputs says why it has no mark.
    a.key(KeyCode::Esc);
    a.key(KeyCode::Char('j'));
    a.key(KeyCode::Enter);
    let s = screen(&a);
    assert!(
        s.contains("digest: not read (no pr.json beside the card)"),
        "{s}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_rules_file_replaces_the_built_in_profile() {
    // Without crates/post/ as a safety path, 202 has no wait reason left.
    let dir = cache("rules", &[202]);
    let own = parse(&CAMCRAFT_RULES.replace("\"crates/post/\",", ""), "own").expect("rules");
    let (entries, _) = load_with(&dir, &own).expect("load");
    let a = App::new(entries, 0, "2026-12-10".to_string());
    assert_eq!(
        a.left.iter().map(|(n, _)| *n).collect::<Vec<_>>(),
        vec![202]
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn bad_or_foreign_inputs_leave_the_card_unread() {
    let dir = cache("unread", &[202]);
    let card = card_dir(&dir, 202, &case_head(202));
    let rules = review_tui::digest::camcraft().expect("rules");
    let judge = || judge_card(&card, 202, &case_head(202), &rules, REPO);
    assert!(matches!(judge(), Queue::Waits { .. }));
    // No collaborators: the reviews and "outside" cannot be read.
    std::fs::rename(card.join("collaborators.json"), card.join("c")).unwrap();
    assert_eq!(
        judge(),
        Queue::Unread("no collaborators.json beside the card".into())
    );
    std::fs::rename(card.join("c"), card.join("collaborators.json")).unwrap();
    // A pr.json of another PR or head.
    let other = judge_card(&card, 202, &"a".repeat(40), &rules, REPO);
    assert!(
        matches!(other, Queue::Unread(ref w) if w.contains("is not for PR #202")),
        "{other:?}"
    );
    // A pr.json without a field the digest needs (an old recording).
    let mut v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(card.join("pr.json")).unwrap()).unwrap();
    v.as_object_mut().unwrap().remove("mergeable");
    std::fs::write(card.join("pr.json"), v.to_string()).unwrap();
    assert_eq!(judge(), Queue::Unread("pr.json lacks mergeable".into()));
    std::fs::remove_dir_all(&dir).unwrap();
}
