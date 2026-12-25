//! At most three hints for a setup stand in the open; the rest wait behind one line
//! (CamCraftLabs#1290).
//! Provenance: our own test.

use super::*;

fn list(n: usize) -> Vec<Hint> {
    let one = |i: usize| hint(&i.to_string(), format!("Hint {i}."));
    (1..=n).map(one).collect()
}

const OPEN: &str = "Good to know: Hint 1. Hint 2. Hint 3.";

#[test]
fn the_first_three_hints_are_shown_and_the_rest_are_counted() {
    let five = list(5);
    let line = report_line(&five, false).unwrap_or_default();
    assert_eq!(line, format!("{OPEN} More hints: 2 (--all shows them)."));
    let line = panel_line("top", &five).unwrap_or_default();
    let more = "More hints: 2 (in the exported report).";
    assert_eq!(line, format!("top: {OPEN} {more}"));
    let line = report_line(&five, true).unwrap_or_default();
    assert_eq!(line, format!("{OPEN} Hint 4. Hint 5."));
    assert_eq!(split(&five).1.len(), 2);
}

#[test]
fn three_hints_need_no_line_to_open_and_none_give_no_line() {
    assert_eq!(report_line(&list(3), false).as_deref(), Some(OPEN));
    assert_eq!(report_line(&[], false), None);
    assert_eq!(panel_line("top", &[]), None);
}

#[test]
fn the_page_opens_the_rest() {
    let page = crate::page::setup_hints(&list(4));
    let rest = "<details class=\"dim\"><summary>More hints: 1</summary>Hint 4.</details>";
    assert!(page.contains(&format!("{OPEN}</p>")), "{page}");
    assert!(page.ends_with(rest), "{page}");
    assert!(!crate::page::setup_hints(&list(3)).contains("<details"));
}
