//! The panel's rows after the review of PR #352 (CamCraftLabs#309): a group fix takes exactly
//! the group's places, a click on the clean part's sentence is not an error, a saved panel that
//! does not read says so (on a click and on a fix), and a run that cannot be logged still stands
//! (and the review of PR #354). The summary table's rows put the score first (CamCraftLabs#384).

use machinability::Settings;
use machinability::fix::Pick;
use machinability_plugin::list::{self, Saved, View};
use machinability_plugin::report::{Cell, screen};
use machinability_plugin::saved::{self, Button, Read};
use machinability_plugin::{fix, panel, rate, runlog};

fn read(rel: &str) -> String {
    let p = format!(
        "{}/../../data/machinability/{rel}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

/// Two sharp-corner groups with the same measured value: by `Pick::Like` (rule, measured value,
/// limit) they would be one; the groups of CamCraftLabs#263 also match severity and reason.
fn two_groups() -> list::Model {
    let place = |n: usize| list::Place {
        id: format!("{n}|F{n}"),
        text: format!("{n}. corner"),
    };
    let problem = |id: &str, severity: &str, ns: &[usize]| list::Problem {
        id: id.into(),
        severity: severity.into(),
        count: ns.len(),
        measured: Some("R0".into()),
        places: ns.iter().map(|&n| place(n)).collect(),
        findings: ns.to_vec(),
    };
    list::Model {
        rules: vec![list::Rule {
            id: "r1|F1".into(),
            rule_id: list::FIXABLE.into(),
            title: "Sharp inside corner".into(),
            count: 5,
            points: 10.0,
            problems: vec![
                problem("g1|F1", "Costly", &[1, 3]),
                problem("g2|F2", "Cannot be made as designed", &[2, 4, 5]),
            ],
        }],
        radius: 3.9,
        rating: Vec::new(),
        fixes: Vec::new(),
        checks: Vec::new(),
    }
}

/// A fix of a group's row takes its own places, never a place of a sibling group that has the
/// same measured value and limit; the fix area counts the same places.
#[test]
fn a_group_fix_takes_only_the_groups_places() {
    let m = two_groups();
    assert_eq!(
        fix::row_pick("g2|F2", false, Some(&m)),
        Ok(Pick::Numbers(vec![2, 4, 5]))
    );
    assert_eq!(
        fix::row_pick("3|F3", true, Some(&m)),
        Ok(Pick::Numbers(vec![1, 3]))
    );
    assert_eq!(
        fix::row_pick("3|F3", false, Some(&m)),
        Ok(Pick::Numbers(vec![3]))
    );
    assert_eq!(fix::row_pick("r1|F1", false, Some(&m)), Ok(Pick::All));
    assert_eq!(
        list::chosen(&m, Some("g2|F2")),
        ["Fix chosen rounds all 3 corners like this with R3.9. Undo goes back."]
    );
    // A list saved before the numbers were kept still reads, and falls back to the row id.
    let mut old = serde_json::to_value(&m).expect("json");
    old["rules"][0]["problems"][1]
        .as_object_mut()
        .expect("problem")
        .remove("findings");
    let old: list::Model = serde_json::from_value(old).expect("old list reads");
    assert_eq!(fix::row_pick("g2|F2", false, Some(&old)), Ok(Pick::Like(2)));
}

/// The clean part's list is a sentence: a click on one of its rows is neither a finding nor
/// an error.
#[test]
fn a_click_on_the_clean_sentence_is_not_an_error() {
    let r = rate(
        &read("solidcraft/clean.step"),
        &Settings::default(),
        &["Body1".into()],
        &[],
    )
    .expect("rate");
    let cells = list::rows(&r.model, &View::default());
    let ids: Vec<&str> = cells
        .iter()
        .filter(|(p, _)| p.ends_with("/id"))
        .filter_map(|(_, c)| match c {
            machinability_plugin::report::Cell::Text(t) => Some(t.as_str()),
            _ => None,
        })
        .collect();
    assert!(!ids.is_empty());
    // Every row is a sentence but the checks row of CamCraftLabs#337, which opens the checks.
    assert_eq!(ids.iter().filter(|id| **id == list::CHECKS_ROW).count(), 1);
    for id in ids {
        assert!(list::is_info_row(id) || id == list::CHECKS_ROW, "{id}");
        assert_eq!(list::kind(id), None);
    }
    assert!(!list::is_info_row(list::CHECKS_ROW));
    for id in ["x", "none", "none1x", "1|F1", "g1|F1", "r1|F1"] {
        assert!(!list::is_info_row(id), "{id}");
    }
}

/// A saved panel that is empty is no panel; one that does not read says what to do.
#[test]
fn a_saved_panel_that_does_not_read_says_so() {
    assert_eq!(list::parse_saved(b""), Ok(None));
    assert_eq!(list::parse_saved(b" \n"), Ok(None));
    let e = list::parse_saved(b"{not json").expect_err("corrupt");
    assert!(e.ends_with("press Rate again."), "{e}");
    let saved = Saved {
        model: two_groups(),
        view: View::default(),
        chosen: Some("g2|F2".into()),
        status: "Rated the design as it is now.".into(),
    };
    let bytes = serde_json::to_vec(&saved).expect("json");
    assert_eq!(list::parse_saved(&bytes), Ok(Some(saved)));
}

/// A run whose log line cannot be stored still stands; SolidCraft's log says so. The line goes
/// to SolidCraft's plugin log, whose limit is `fix::LOG_BYTES` (component.rs `say`).
#[test]
fn a_run_that_cannot_be_logged_says_so() {
    let why = runlog::not_logged("fix-all", "LimitExceeded(\"storage\")");
    assert!(
        why.starts_with("machinability: the fix-all run worked"),
        "{why}"
    );
    assert!(why.len() <= fix::LOG_BYTES);
}

/// Storing the run's line is best effort (review of PR #354): a failure becomes only a line for
/// SolidCraft's log, never an error of the run; a stored line gives none.
#[test]
fn a_failed_log_line_is_only_a_warning() {
    let failed: Result<(), &str> = Err("LimitExceeded(\"storage\")");
    assert_eq!(
        runlog::best_effort("fix-row", failed),
        Some(runlog::not_logged(
            "fix-row",
            "\"LimitExceeded(\\\"storage\\\")\""
        ))
    );
    assert_eq!(runlog::best_effort::<&str>("rate", Ok(())), None);
}

/// A saved panel that is not there is none; one that cannot be read, or does not read, says to
/// rate again (review of PR #354: `load` read every read error as no panel).
#[test]
fn a_saved_panel_read_error_is_not_no_panel() {
    assert!(saved::is_missing("path", "no such file"));
    assert!(!saved::is_missing(
        "path",
        "only regular files are supported"
    ));
    assert!(!saved::is_missing("grant", "no such file"));
    assert_eq!(saved::panel(Read::Missing), Ok(None));
    assert_eq!(saved::panel(Read::Bytes(Vec::new())), Ok(None));
    let e = saved::panel(Read::Failed(
        "SolidCraft did not allow the plugin to do this: files.read.".into(),
    ))
    .expect_err("read error");
    assert_eq!(
        e,
        "The panel's saved list cannot be read (SolidCraft did not allow the plugin to do this: files.read): press Rate again."
    );
    let e = saved::panel(Read::Bytes(b"{not json".to_vec())).expect_err("corrupt");
    assert!(e.ends_with("press Rate again."), "{e}");
}

/// Only the one closing full stop of a read error is dropped; an ellipsis that `fix::clip` put
/// on a long reason stays whole (review of PR #357: `trim_end_matches` took every dot).
#[test]
fn a_read_error_keeps_its_ellipsis() {
    let e = saved::panel(Read::Failed("the file is too big...".into())).expect_err("read error");
    assert_eq!(
        e,
        "The panel's saved list cannot be read (the file is too big...): press Rate again."
    );
    let e = saved::panel(Read::Failed("no access..".into())).expect_err("read error");
    assert_eq!(
        e,
        "The panel's saved list cannot be read (no access.): press Rate again."
    );
}

/// A fix button on a saved panel that does not read changes nothing and says to rate again; it
/// never falls back to `Pick::Like`, which can take a sibling group's places (review of PR #354).
/// **Fix chosen** on one place needs no list, so it still takes that one finding (review of
/// PR #357).
#[test]
fn a_fix_on_an_unreadable_panel_refuses() {
    let m = two_groups();
    let text = list::parse_saved(b"{not json").expect_err("corrupt");
    for (row, like) in [
        ("g2|F2", false),
        ("g2|F2", true),
        ("3|F3", true),
        ("r1|F1", false),
    ] {
        assert_eq!(
            saved::button(row, like, Err(&text)),
            Ok(Button::Refuse(text.clone())),
            "{row}"
        );
    }
    assert_eq!(
        saved::button("3|F3", false, Err(&text)),
        Ok(Button::Take(Pick::Numbers(vec![3])))
    );
    assert_eq!(
        saved::button("g2|F2", false, Ok(Some(&m))),
        Ok(Button::Take(Pick::Numbers(vec![2, 4, 5])))
    );
    // No saved panel at all keeps the row id's pick, as before.
    assert_eq!(
        saved::button("g2|F2", false, Ok(None)),
        Ok(Button::Take(Pick::Like(2)))
    );
    assert!(saved::button("x", false, Ok(Some(&m))).is_err());
}

/// A click on a place row of a panel that does not read says first that **Fix chosen** still
/// fixes it, as `button` does; any other row keeps the sentence alone (review of PR #410).
#[test]
fn a_click_on_a_place_of_an_unreadable_panel_says_fix_chosen_works() {
    let text = list::parse_saved(b"{not json").expect_err("corrupt");
    let place = saved::click_status("3|F3", &text);
    assert_eq!(place, saved::PLACE_STILL_FIXES);
    // The sentence fits the status rows whole: no row ends in the "..." of a clipped status.
    let rows: Vec<String> = panel::status(&place)
        .into_iter()
        .filter(|(path, _)| path.ends_with("/text"))
        .filter_map(|(_, cell)| match cell {
            Cell::Text(t) => Some(t),
            _ => None,
        })
        .collect();
    assert_eq!(rows.join(" ").trim_end(), place, "{rows:?}");
    for row in ["g2|F2", "r1|F1", "x"] {
        assert_eq!(saved::click_status(row, &text), text, "{row}");
    }
    // The status names the fix only where the button takes it.
    for row in ["3|F3", "g2|F2", "r1|F1", "x"] {
        let takes = matches!(saved::button(row, false, Err(&text)), Ok(Button::Take(_)));
        assert_eq!(saved::click_status(row, &text) != text, takes, "{row}");
    }
}

/// The fix area of a group in a list saved before the numbers were kept says that the fix may
/// take more than the row counts (review of PR #354).
#[test]
fn the_fix_area_of_an_old_list_says_it_may_take_more() {
    let mut old = two_groups();
    old.rules[0].problems[1].findings.clear();
    let text = list::chosen(&old, Some("g2|F2")).join(" ");
    assert!(
        text.starts_with("Fix chosen rounds every corner like this (3 here;"),
        "{text}"
    );
    assert!(text.contains("press Rate again"), "{text}");
    // The group that still has its numbers keeps the exact count.
    assert_eq!(
        list::chosen(&old, Some("g1|F1")),
        ["Fix chosen rounds all 2 corners like this with R3.9. Undo goes back."]
    );
}

/// The summary table's rows in the order SolidCraft draws them: by row number
/// (`craft-plugin` `ui.rs` `rows`), from the `/summary/<row>/text` cells.
fn summary(cells: &[(String, Cell)]) -> Vec<String> {
    let mut rows: Vec<(usize, String)> = cells
        .iter()
        .filter_map(|(p, c)| {
            let row = p.strip_prefix("/summary/")?.strip_suffix("/text")?;
            match c {
                Cell::Text(t) => Some((row.parse().ok()?, t.clone())),
                _ => None,
            }
        })
        .collect();
    rows.sort();
    rows.into_iter().map(|(_, t)| t).collect()
}

/// CamCraftLabs#384: SolidCraft shows about three rows of the summary table and scrolls the
/// rest, so the score is its first row, then the status; a status from the listener alone
/// leaves the score where it is.
#[test]
fn the_score_is_the_first_row_of_the_summary() {
    let s = Settings {
        tool_min_radius: 1.0,
        directions: machinability::settings::six_axes(),
        ..Settings::default()
    };
    let m = rate(
        &read("solidcraft/slot_plate.step"),
        &s,
        &["Body1".into()],
        &[],
    )
    .expect("rate")
    .model;
    let saved = Saved {
        model: m.clone(),
        view: View::default(),
        chosen: None,
        status: "The design has changed since this rating: press Rate again.".into(),
    };
    let rows = summary(&screen(&saved));
    assert!(rows[0].starts_with("Score "), "{rows:?}");
    let k = panel::rows_of(&m.rating[0], panel::SCORE_ROWS).len();
    assert_eq!(rows[..k].join(" "), m.rating[0]);
    assert_eq!(
        rows[k..k + 2].join(" "),
        "The design has changed since this rating: press Rate again."
    );
    assert!(rows.iter().any(|r| r.contains("faces")), "{rows:?}");
    // The listener writes the status rows only, under the score.
    assert_eq!(summary(&panel::status("ok"))[0], "ok");
    for (p, _) in panel::status("ok") {
        let row: usize = p
            .split('/')
            .nth(2)
            .and_then(|r| r.parse().ok())
            .expect("row");
        assert!((panel::STATUS_ROW..panel::RATING_ROW).contains(&row), "{p}");
    }
    // The longest verdict takes two rows, both above the status, and every row fits.
    let long = vec![
        "Score 12 of 100: impossible on 3-axis as designed.".to_string(),
        "3 setups.".to_string(),
    ];
    let mut cells = panel::summary_rows(&long);
    cells.extend(panel::status("Rated the design as it is now."));
    let rows = summary(&cells);
    assert!(rows.iter().all(|r| r.chars().count() <= panel::WIDTH));
    assert_eq!(
        rows[..2].join(" "),
        "Score 12 of 100: impossible on 3-axis as designed."
    );
    assert_eq!(rows[2], "Rated the design as it is now.");
    assert_eq!(rows.last().map(String::as_str), Some("3 setups."));
    assert!(panel::summary_rows(&[]).is_empty());
    // `rating_rows` (the Moldability panel's summary) keeps every line under the status.
    let mut under = panel::status("Checked.");
    under.extend(panel::rating_rows(&long));
    assert_eq!(summary(&under)[0], "Checked.");
}

/// A panel kept by 0.2.0 has the score sentence already broken into two lines; after the upgrade
/// a click draws it whole in the score rows, not its second half under the status (review of
/// CamCraftLabs#389).
#[test]
fn a_score_kept_in_two_lines_by_0_2_0_is_drawn_whole() {
    let score = "Score 12 of 100: impossible on 3-axis as designed.";
    let old: Vec<String> = panel::rows_of(score, 2)
        .into_iter()
        .chain(["3 setups.".to_string()])
        .collect();
    assert_eq!(old.len(), 3, "the 0.2.0 lines: {old:?}");
    let mut cells = panel::summary_rows(&old);
    cells.extend(panel::status("Rated the design as it is now."));
    let rows = summary(&cells);
    assert_eq!(rows[..2].join(" "), score);
    assert_eq!(rows[2], "Rated the design as it is now.");
    assert_eq!(rows.last().map(String::as_str), Some("3 setups."));
    assert_eq!(rows.iter().filter(|r| !r.is_empty()).count(), 4, "{rows:?}");
    // A score that fits one line, and a first line that is not a score, are left as they are.
    let new = vec!["Score 90 of 100: easy.".to_string(), "1 setup".to_string()];
    let rows = summary(&panel::summary_rows(&new));
    assert_eq!(rows, ["Score 90 of 100: easy.", "1 setup"]);
}
