//! The recorded set of real waiting CamCraft PRs (CamCraftLabs#31), driven
//! with keys over the cards committed under tests/fixtures/cards. See the
//! README beside the cards for why each PR waited, what its base is and what
//! its checks hold; every card's base is the merge-base rule of the review
//! fix (B1). The committed cards keep the wording of the script that recorded
//! them: their formula baseline was CamCraft main `de7fdfae`, not each card's
//! own merge-base; the README beside the cards states this.

use std::path::{Path, PathBuf};

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;
use review_card::Risk;
use review_card::checks::CheckStatus;
use review_card::is_full_sha;
use review_tui::app::{App, Mode, load};
use review_tui::graphics::Protocol;
use review_tui::post::{parse_iso, sign_line};
use review_tui::ui::{draw, images};

/// The recorded set of real waiting PRs (CamCraftLabs#31), committed by
/// crates/review-card/scripts/record-set.sh; see the README beside it.
fn recorded_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cards")
}

fn app(dir: &Path) -> App {
    let now = parse_iso("2026-12-08T12:00:00Z").expect("time");
    App::new(load(dir).expect("load").0, now, "2026-12-08".to_string())
}

fn screen(app: &App) -> String {
    let mut t = Terminal::new(TestBackend::new(140, 24)).expect("term");
    t.draw(|f| draw(f, app)).expect("draw");
    let buf = t.backend().buffer().clone();
    buf.content()
        .chunks(140)
        .map(|r| r.iter().map(|c| c.symbol()).collect::<String>() + "\n")
        .collect()
}

fn keys(app: &mut App, s: &str) {
    for c in s.chars() {
        app.key(KeyCode::Char(c));
    }
}

#[test]
fn the_recorded_real_pr_set_loads_and_signs_by_exact_head() {
    let dir = recorded_dir();
    let a = app(&dir);
    // Class A first, then the oldest first: the queue order of the recording.
    let prs: Vec<u64> = a.visible().iter().map(|e| e.card.pr).collect();
    assert_eq!(prs, vec![5896, 6055, 6071]);
    assert!(a.visible().iter().all(|e| e.card.risk == Risk::A));
    // The set was recorded before the digest queue (CamCraftLabs#180): its
    // cards keep no digest inputs, so none leaves the queue and none gets a
    // mark; the order stays the recording's.
    assert!(a.left.is_empty());
    assert!(
        a.visible()
            .iter()
            .all(|e| matches!(e.queue, review_tui::digest::Queue::Unread(_)))
    );
    let s = screen(&a);
    assert!(s.contains("#5896"), "{s}");
    // Every card is for one exact head, over its own merge-base, and the sign
    // line carries the head.
    for e in a.visible() {
        assert!(is_full_sha(&e.card.head), "{}", e.card.head);
        assert!(is_full_sha(&e.card.base), "{}", e.card.base);
        let line = sign_line(e.card.pr, &e.card.head, "ship it", "2026-12-08").unwrap();
        assert!(
            line.starts_with(&format!("Maintainer: #{}", e.card.pr)),
            "{line}"
        );
        assert!(line.contains(&e.card.head), "{line}");
        // Recorded before the collaborator check (CamCraftLabs#179): the
        // cards still load and say the authors were not checked.
        let r = e.card.reviews.as_ref().expect("recorded with reviews");
        assert!(!r.collaborators_checked, "#{}", e.card.pr);
        assert!(r.entries.iter().all(|x| x.collaborator.is_none()));
    }
    // The docs-only PR of the set is class A over nothing else: the first
    // recording called it B on main's own changes (review B1); the merge-base
    // base is the fix, and this card is its pin on the recorded set.
    {
        let visible = a.visible();
        let docs = visible
            .iter()
            .find(|e| e.card.pr == 5896)
            .expect("5896 is in the set");
        assert_eq!(docs.card.risk, Risk::A);
        let n = &docs.card.counts;
        assert_eq!(n.changed + n.added + n.removed, 0, "{n:?}");
    }
    // The detail of a card shows the formula check with its findings, not a
    // silent pass. The committed cards were recorded before the merge-base
    // rewiring (review S1 of the delta review), so they carry the first
    // wiring's wording: the baseline was CamCraft main `de7fdfae` and the
    // mark is `[also on main]`; the current script marks against each card's
    // own merge-base with `[also at the base]`, so a re-recording with it
    // changes this pin (the README beside the cards says the same).
    let mut a = a;
    a.key(KeyCode::Enter);
    assert_eq!(a.mode, Mode::Detail);
    let s = screen(&a);
    assert!(s.contains("formula-checks"), "{s}");
    assert!(s.contains("FORMULA-SCALLOP-STEPOVER"), "{s}");
    assert!(s.contains("FORMULA-SCALLOP-CUSP"), "{s}");
    assert!(s.contains("[also on main]"), "{s}");
}

#[test]
fn the_recorded_set_keeps_its_block_plot_view_with_an_image_protocol() {
    // CamCraftLabs#182: inline images change nothing for the recorded cards.
    // They have status `none` (no posted program changed), so with any
    // protocol, or none, `v` is the same block-plot view and places no image.
    let dir = recorded_dir();
    let n = app(&dir).visible().len();
    for i in 0..n {
        let mut shown = Vec::new();
        for g in [None, Some(Protocol::Kitty), Some(Protocol::Iterm2)] {
            let mut a = app(&dir);
            a.graphics = g;
            a.sel = i;
            a.key(KeyCode::Char('v'));
            assert_eq!(a.mode, Mode::Toolpath);
            let c = &a.current().expect("card").card;
            assert!(["none", "text"].contains(&c.pictures.status.as_str()));
            assert!(images(&a, Rect::new(0, 0, 140, 24)).is_empty());
            let s = screen(&a);
            assert!(s.contains("Toolpath (block plot, XY)"), "{s}");
            assert!(s.contains("no posted program changed"), "{s}");
            shown.push(s);
        }
        assert!(shown.iter().all(|s| *s == shown[0]), "card {i}");
    }
}

#[test]
fn pressing_s_over_the_recorded_set_signs_the_exact_head() {
    // The sign flows through the TUI itself, over a recorded card: `s`, the
    // words, the confirmation, `y`. The dry-run log carries the exact line,
    // down to the 40-digit head of the card (review N1).
    let dir = recorded_dir();
    let mut a = app(&dir);
    let (pr, head) = {
        let first = a.visible()[0];
        (first.card.pr, first.card.head.clone())
    };
    a.key(KeyCode::Char('s'));
    assert!(matches!(a.mode, Mode::Input(..)), "{:?}", a.mode);
    keys(&mut a, "ship it");
    a.key(KeyCode::Enter);
    assert!(matches!(a.mode, Mode::Confirm(_)), "{:?}", a.mode);
    let s = screen(&a);
    assert!(s.contains("Confirm"), "{s}");
    a.key(KeyCode::Char('y'));
    assert!(a.message.contains("1 dry run(s) recorded"), "{}", a.message);
    let line = sign_line(pr, &head, "ship it", "2026-12-08").unwrap();
    assert!(
        a.log.iter().any(|l| l.trim() == line),
        "{:?} wants {line}",
        a.log
    );
    assert!(line.contains(&head), "{line}");
}

#[test]
fn recorded_cards_read_back_with_cl_check_not_run() {
    // The recorded cards are older than the cl-check report in the card
    // (CamCraftLabs#181): they read back unchanged, with cl-check `not-run`
    // and their own recorded reason, never as a pass.
    let dir = recorded_dir();
    let mut a = app(&dir);
    assert_eq!(a.visible().len(), 3);
    for e in a.visible() {
        let k: Vec<_> = e
            .card
            .checks
            .iter()
            .filter(|k| k.name == "cl-check")
            .collect();
        assert_eq!(k.len(), 1, "#{}", e.card.pr);
        assert_eq!(k[0].status, CheckStatus::NotRun, "#{}", e.card.pr);
        assert!(k[0].findings.is_empty(), "#{}", e.card.pr);
        assert!(
            k[0].detail.contains("docs/clcheck-report.md"),
            "{}",
            k[0].detail
        );
    }
    a.key(KeyCode::Enter);
    let s = screen(&a);
    assert!(s.contains("cl-check: not run"), "{s}");
}
