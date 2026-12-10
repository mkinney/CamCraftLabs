//! The detail of a card built with a collaborator list (CamCraftLabs#179):
//! the review count says it was checked, and a review by someone who is not
//! a collaborator is listed but marked not counted.

use std::path::{Path, PathBuf};

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode;
use review_card::card::Tree;
use review_card::{Inputs, build, card_dir, collaborators, write};
use review_tui::app::{App, Mode, load};
use review_tui::post::parse_iso;
use review_tui::ui::draw;

const P: &str = "examples/catalog/2d/slots/slots.nc";
const HEAD: &str = "2121212121212121212121212121212121212121";

fn card(tag: &str, list: Option<&[String]>) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("review-tui-collab-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let tree: Tree = [(P.to_string(), "G0 X1\n".to_string())].into();
    let json = format!(
        r#"{{"title":"t","author":{{"login":"dev"}},"createdAt":"2026-12-05T10:00:00Z",
        "reviews":[{{"author":{{"login":"collab"}},"state":"COMMENTED","submittedAt":"2026-12-06T08:00:00Z",
          "body":"<!-- pr-reviewer: {HEAD} -->\nVerdict: clean"}}],
        "comments":[{{"author":{{"login":"outsider"}},"createdAt":"2026-12-06T09:00:00Z",
          "body":"<!-- pr-reviewer: {HEAD} -->\nVerdict: clean"}}]}}"#
    );
    let (c, diffs) = build(&Inputs {
        pr: 21,
        head: HEAD,
        base: "b",
        base_tree: &tree,
        head_tree: &tree,
        pr_json: Some(&json),
        lint: None,
        formula_findings: None,
        formula_findings_base: None,
        collaborators: list,
        clcheck_report: None,
    })
    .expect("build");
    write(&card_dir(&dir, 21, HEAD), &c, &diffs).expect("write");
    dir
}

fn detail(dir: &Path) -> String {
    let now = parse_iso("2026-12-06T12:00:00Z").expect("time");
    let mut a = App::new(load(dir).expect("load").0, now, "2026-12-06".to_string());
    a.key(KeyCode::Enter);
    assert_eq!(a.mode, Mode::Detail);
    let mut t = Terminal::new(TestBackend::new(120, 40)).expect("term");
    t.draw(|f| draw(f, &a)).expect("draw");
    t.backend()
        .buffer()
        .content()
        .chunks(120)
        .map(|r| r.iter().map(|c| c.symbol()).collect::<String>() + "\n")
        .collect()
}

#[test]
fn a_checked_card_counts_the_collaborator_and_marks_the_outsider() {
    let list = collaborators::parse(r#"["collab"]"#).expect("list");
    let dir = card("checked", Some(&list));
    let s = detail(&dir);
    assert!(
        s.contains("reviews at this head: 1 (by collaborators)"),
        "{s}"
    );
    assert!(s.contains("outsider"), "{s}");
    assert!(s.contains("[not a collaborator: not counted]"), "{s}");
    std::fs::remove_dir_all(&dir).expect("rm");
}

#[test]
fn an_unchecked_card_counts_both_and_says_not_checked() {
    let dir = card("unchecked", None);
    let s = detail(&dir);
    assert!(
        s.contains("reviews at this head: 2 (collaborators not checked)"),
        "{s}"
    );
    assert!(!s.contains("not a collaborator"), "{s}");
    std::fs::remove_dir_all(&dir).expect("rm");
}
