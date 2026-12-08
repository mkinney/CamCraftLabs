//! The TUI driven with keys over cards that review-card built (CamCraftLabs#31).
//! The synthetic fixtures below are made-up PRs; the last test drives the
//! recorded set of real waiting CamCraft PRs under tests/fixtures/cards.

use std::path::{Path, PathBuf};

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode;
use review_card::card::Tree;
use review_card::{Inputs, Risk, build, card_dir, is_full_sha, write};
use review_tui::app::{App, Mode, load};
use review_tui::post::{parse_iso, sign_line};
use review_tui::ui::draw;

const P: &str = "examples/catalog/2d/slots/slots.nc";

fn head(n: u8) -> String {
    format!("{n:02x}").repeat(20)
}

/// PR 11: class A, PR 12: class A (older), PR 13: class B.
fn fixture(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("review-tui-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let base: Tree = [(P.to_string(), "G0 X1\nG1 Y2\n".to_string())].into();
    for (pr, changed, created) in [
        (11u64, false, "2026-12-05T10:00:00Z"),
        (12, false, "2026-12-04T10:00:00Z"),
        (13, true, "2026-12-01T10:00:00Z"),
    ] {
        let h: Tree = if changed {
            [(P.to_string(), "G0 X1\nG1 Y3\n".to_string())].into()
        } else {
            base.clone()
        };
        let hd = head(pr as u8);
        let json = format!(
            r#"{{"title":"PR {pr} title","author":{{"login":"dev"}},"createdAt":"{created}","labels":[],"reviews":[],"comments":[],"statusCheckRollup":[{{"conclusion":"SUCCESS"}}]}}"#
        );
        let (c, diffs) = build(&Inputs {
            pr,
            head: &hd,
            base: "b",
            base_tree: &base,
            head_tree: &h,
            pr_json: Some(&json),
            lint: None,
            formula_findings: None,
        })
        .expect("build");
        write(&card_dir(&dir, pr, &hd), &c, &diffs).expect("write");
    }
    dir
}

fn app(dir: &Path) -> App {
    let now = parse_iso("2026-12-06T12:00:00Z").expect("time");
    App::new(load(dir).expect("load").0, now, "2026-12-06".to_string())
}

fn screen(app: &App) -> String {
    screen_w(app, 140)
}

fn screen_w(app: &App, w: u16) -> String {
    let mut t = Terminal::new(TestBackend::new(w, 24)).expect("term");
    t.draw(|f| draw(f, app)).expect("draw");
    let buf = t.backend().buffer().clone();
    buf.content()
        .chunks(w as usize)
        .map(|r| r.iter().map(|c| c.symbol()).collect::<String>() + "\n")
        .collect()
}

fn keys(app: &mut App, s: &str) {
    for c in s.chars() {
        app.key(KeyCode::Char(c));
    }
}

/// The recorded set of real waiting PRs (CamCraftLabs#31), committed by
/// crates/review-card/scripts/record-set.sh on 2026-12-08; see the README
/// beside it for why each PR waited and what its card holds.
fn recorded_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cards")
}

#[test]
fn the_recorded_real_pr_set_loads_and_signs_by_exact_head() {
    let dir = recorded_dir();
    let a = app(&dir);
    // Class A first, then the oldest first: the queue order of the recording.
    let prs: Vec<u64> = a.visible().iter().map(|e| e.card.pr).collect();
    assert_eq!(prs, vec![6071, 5824, 5896, 6055]);
    assert_eq!(a.visible()[0].card.risk, Risk::A);
    assert!(a.visible()[1..].iter().all(|e| e.card.risk == Risk::B));
    let s = screen(&a);
    assert!(s.contains("#6071"), "{s}");
    // Every card is for one exact head, and the sign line carries it.
    for e in a.visible() {
        assert!(is_full_sha(&e.card.head), "{}", e.card.head);
        let line = sign_line(e.card.pr, &e.card.head, "ship it", "2026-12-08").unwrap();
        assert!(
            line.starts_with(&format!("Maintainer: #{}", e.card.pr)),
            "{line}"
        );
        assert!(line.contains(&e.card.head), "{line}");
    }
    // The detail of the class A PR shows the wired formula check with its
    // findings, not a silent pass.
    let mut a = a;
    a.key(KeyCode::Enter);
    assert_eq!(a.mode, Mode::Detail);
    let s = screen(&a);
    assert!(s.contains("formula-checks"), "{s}");
    assert!(s.contains("FORMULA-SCALLOP-STEPOVER"), "{s}");
    assert!(s.contains("FORMULA-SCALLOP-CUSP"), "{s}");
    // The toolpath view names the changed program of a class B PR.
    keys(&mut a, "q");
    keys(&mut a, "/5824");
    a.key(KeyCode::Enter);
    keys(&mut a, "v");
    assert_eq!(a.mode, Mode::Toolpath);
    let s = screen(&a);
    assert!(s.contains("drill_default_r_plane"), "{s}");
}

#[test]
fn queue_puts_class_a_first_oldest_first() {
    let dir = fixture("order");
    let a = app(&dir);
    let prs: Vec<u64> = a.visible().iter().map(|e| e.card.pr).collect();
    assert_eq!(prs, vec![12, 11, 13]);
    let s = screen(&a);
    assert!(s.contains("#12"), "{s}");
    assert!(s.contains("DRY RUN"), "{s}");
    std::fs::remove_dir_all(&dir).expect("rm");
}

#[test]
fn filter_narrows_the_queue_and_detail_shows_the_card() {
    let dir = fixture("filter");
    let mut a = app(&dir);
    keys(&mut a, "/13");
    a.key(KeyCode::Enter);
    assert_eq!(a.visible().len(), 1);
    a.key(KeyCode::Enter);
    assert_eq!(a.mode, Mode::Detail);
    let s = screen(&a);
    assert!(s.contains("risk class B"), "{s}");
    assert!(
        s.contains("Changed examples/catalog/2d/slots/slots.nc (+1 -1)"),
        "{s}"
    );
    assert!(s.contains("nc-lint: not run"), "{s}");
    std::fs::remove_dir_all(&dir).expect("rm");
}

#[test]
fn diff_view_shows_the_nc_diff() {
    let dir = fixture("diff");
    let mut a = app(&dir);
    keys(&mut a, "/13");
    a.key(KeyCode::Enter);
    keys(&mut a, "d");
    let s = screen(&a);
    assert!(s.contains("-G1 Y2") && s.contains("+G1 Y3"), "{s}");
    a.key(KeyCode::Esc);
    assert_eq!(a.mode, Mode::Queue);
    std::fs::remove_dir_all(&dir).expect("rm");
}

#[test]
fn sign_prints_the_exact_line_only_after_confirm_and_sends_nothing() {
    let dir = fixture("sign");
    let mut a = app(&dir); // first row: PR 12
    keys(&mut a, "s");
    keys(&mut a, "looks right");
    a.key(KeyCode::Enter);
    assert!(matches!(a.mode, Mode::Confirm(_)));
    let s = screen(&a);
    assert!(s.contains("Maintainer: #12"), "{s}");
    assert!(
        a.log.is_empty(),
        "nothing is recorded before the confirmation"
    );
    keys(&mut a, "y");
    let want = format!(
        "Maintainer: #12 · {} · approve · \"looks right\" · 2026-12-06",
        head(12)
    );
    assert_eq!(a.log.len(), 2);
    assert!(a.log[0].starts_with("DRY RUN: would post on NeoTech/Camcraft#12"));
    assert_eq!(a.log[1], format!("  {want}"));
    std::fs::remove_dir_all(&dir).expect("rm");
}

#[test]
fn cancel_records_nothing() {
    let dir = fixture("cancel");
    let mut a = app(&dir);
    keys(&mut a, "sok");
    a.key(KeyCode::Enter);
    keys(&mut a, "n");
    assert!(a.log.is_empty());
    assert_eq!(a.mode, Mode::Queue);
    std::fs::remove_dir_all(&dir).expect("rm");
}

#[test]
fn batch_sign_takes_class_a_only_with_one_confirmation() {
    let dir = fixture("batch");
    let mut a = app(&dir);
    keys(&mut a, " j "); // mark 12, move to 11, mark 11
    keys(&mut a, "j "); // PR 13 is class B: refused
    assert!(a.message.contains("class B"), "{}", a.message);
    assert_eq!(a.marked.iter().copied().collect::<Vec<_>>(), vec![11, 12]);
    keys(&mut a, "Sbatch ok");
    a.key(KeyCode::Enter);
    keys(&mut a, "y");
    let signs: Vec<&String> = a
        .log
        .iter()
        .filter(|l| l.contains("Maintainer: #"))
        .collect();
    assert_eq!(signs.len(), 2);
    assert!(a.marked.is_empty());
    std::fs::remove_dir_all(&dir).expect("rm");
}

#[test]
fn hold_and_ask_are_dry_runs_too() {
    let dir = fixture("holdask");
    let mut a = app(&dir);
    keys(&mut a, "hy");
    assert!(a.log[0].contains("held-for-merge") && a.log[0].contains("#12"));
    keys(&mut a, "aWhy is the feed changed?");
    a.key(KeyCode::Enter);
    keys(&mut a, "y");
    assert!(a.log.iter().any(|l| l.contains("Why is the feed changed?")));
    std::fs::remove_dir_all(&dir).expect("rm");
}

#[test]
fn empty_words_are_refused_before_the_confirmation() {
    let dir = fixture("empty");
    let mut a = app(&dir);
    keys(&mut a, "s");
    a.key(KeyCode::Enter);
    assert_eq!(a.mode, Mode::Queue);
    assert!(a.message.contains("words"), "{}", a.message);
    std::fs::remove_dir_all(&dir).expect("rm");
}

/// The whole sign line of every action is on screen at 80 columns, with the prompt.
#[test]
fn confirmation_shows_every_sign_line_in_full_at_80_columns() {
    let dir = fixture("conf80");
    let mut a = app(&dir);
    keys(&mut a, " j "); // mark 12 and 11
    keys(&mut a, "Sall fine");
    a.key(KeyCode::Enter);
    assert!(matches!(a.mode, Mode::Confirm(_)));
    let s = screen_w(&a, 80).replace(['\n', ' ', '│'], "");
    for pr in [11u8, 12] {
        let want = format!(
            "Maintainer:#{pr}·{}·approve·\"allfine\"·2026-12-06",
            head(pr)
        );
        assert!(s.contains(&want), "missing {want} in {s}");
    }
    assert!(s.contains("[y]") || s.contains("Pressy"), "{s}");
    std::fs::remove_dir_all(&dir).expect("rm");
}

/// A PR marked before a filter is still listed in the confirmation.
#[test]
fn batch_confirmation_lists_marked_prs_hidden_by_the_filter() {
    let dir = fixture("hidden");
    let mut a = app(&dir);
    keys(&mut a, " "); // mark 12
    keys(&mut a, "/11");
    a.key(KeyCode::Enter);
    keys(&mut a, "Sok");
    a.key(KeyCode::Enter);
    let s = screen_w(&a, 140);
    assert!(s.contains("#12"), "{s}");
    std::fs::remove_dir_all(&dir).expect("rm");
}

#[test]
fn a_bad_card_or_a_stray_file_is_skipped_and_reported() {
    let dir = fixture("bad");
    let bad = dir.join("pr-99").join(head(99));
    std::fs::create_dir_all(&bad).expect("mk");
    std::fs::write(bad.join("card.json"), "{").expect("w");
    std::fs::write(dir.join("pr-100"), "not a dir").expect("w");
    let (entries, skipped) = load(&dir).expect("load");
    assert_eq!(entries.len(), 3);
    assert_eq!(skipped.len(), 1, "{skipped:?}");
    assert!(skipped[0].contains("pr-99"));
    std::fs::remove_dir_all(&dir).expect("rm");
}

/// A batch larger than the confirmation pane can show is refused, not clipped.
#[test]
fn a_batch_over_the_cap_is_refused_before_the_confirmation() {
    let dir = std::env::temp_dir().join(format!("review-tui-cap-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let base: Tree = [(P.to_string(), "G0 X1\n".to_string())].into();
    let n = review_tui::app::MAX_BATCH as u64 + 1;
    for pr in 20..20 + n {
        let hd = head(pr as u8);
        let json = r#"{"title":"t","author":{"login":"dev"},"createdAt":"2026-12-01T10:00:00Z","labels":[],"reviews":[],"comments":[],"statusCheckRollup":[]}"#;
        let (c, d) = build(&Inputs {
            pr,
            head: &hd,
            base: "b",
            base_tree: &base,
            head_tree: &base,
            pr_json: Some(json),
            lint: None,
            formula_findings: None,
        })
        .expect("build");
        write(&card_dir(&dir, pr, &hd), &c, &d).expect("write");
    }
    let mut a = app(&dir);
    for _ in 0..n {
        keys(&mut a, " j"); // mark, then move down
    }
    assert_eq!(a.marked.len() as u64, n);
    keys(&mut a, "Sok");
    a.key(KeyCode::Enter);
    assert_eq!(a.mode, Mode::Queue);
    assert!(a.message.contains("at most"), "{}", a.message);
    std::fs::remove_dir_all(&dir).expect("rm");
}

#[test]
fn toolpath_view_draws_before_and_after_plots_for_a_changed_program() {
    let dir = fixture("plot");
    let mut a = app(&dir);
    keys(&mut a, "/13");
    a.key(KeyCode::Enter);
    keys(&mut a, "v");
    assert_eq!(a.mode, Mode::Toolpath);
    let s = screen(&a);
    assert!(s.contains("examples/catalog/2d/slots/slots.nc"), "{s}");
    assert!(
        s.contains("before (main)") && s.contains("after (head)"),
        "{s}"
    );
    assert!(
        s.chars().any(|c| ('\u{2801}'..='\u{28ff}').contains(&c)),
        "{s}"
    );
    // j scrolls the view: the first line leaves the screen
    let row = |s: &str| s.lines().position(|l| l.contains("before (main)"));
    let before = row(&s).expect("header row");
    keys(&mut a, "j");
    let s2 = screen(&a);
    assert_eq!(row(&s2), Some(before - 1), "{s2}");
    // a class A card has no plot and says so
    let mut a = app(&dir);
    keys(&mut a, "/11");
    a.key(KeyCode::Enter);
    a.key(KeyCode::Enter);
    keys(&mut a, "v");
    let s = screen(&a);
    assert!(s.contains("no posted program changed"), "{s}");
    std::fs::remove_dir_all(&dir).expect("rm");
}

#[test]
fn toolpath_view_titles_with_the_program_path_and_names_an_empty_side() {
    let dir = std::env::temp_dir().join(format!("review-tui-title-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    // a path with `__` in it: the title must come from the card, not the file name
    let path = "examples/catalog/2d/a__b/new.nc";
    let base = Tree::new();
    let h: Tree = [(path.to_string(), "G0 X1 Y1\nG1 X5 Y5\n".to_string())].into();
    let hd = head(31);
    let (c, diffs) = build(&Inputs {
        pr: 31,
        head: &hd,
        base: "b",
        base_tree: &base,
        head_tree: &h,
        pr_json: None,
        lint: None,
        formula_findings: None,
    })
    .expect("build");
    write(&card_dir(&dir, 31, &hd), &c, &diffs).expect("write");
    let mut a = app(&dir);
    a.key(KeyCode::Enter);
    keys(&mut a, "v");
    assert_eq!(a.mode, Mode::Toolpath);
    let s = screen(&a);
    assert!(s.contains(&format!("=== {path}")), "{s}");
    assert!(s.contains("(no feed move in XY)"), "{s}");
    std::fs::remove_dir_all(&dir).expect("rm");
}
