//! The shared panel rows (CamCraftLabs#575): wrapping to the panel's width, the summary table's
//! score, status and rating rows, the findings list and the small text helpers.
//! Provenance: our own tests.

use plugin_panel::{
    Cell, RATING_ROW, SCORE_ROWS, STATUS_ROW, STATUS_ROWS, WIDTH, cell_row, later_status,
    later_status_over, list_rows, mm, rating_rows, row, rows_of, score_rows, sentence, severity_id,
    severity_word, status_after_draw, status_fixed, status_rows, status_sentences, text_rows, wrap,
};

/// (path, text) of each text cell.
fn texts(cells: &[(String, Cell)]) -> Vec<(String, String)> {
    cells
        .iter()
        .filter_map(|(p, c)| match c {
            Cell::Text(t) => Some((p.clone(), t.clone())),
            _ => None,
        })
        .collect()
}

/// The texts of the `/text` cells, in order.
fn lines(cells: &[(String, Cell)]) -> Vec<String> {
    texts(cells)
        .into_iter()
        .filter(|(p, _)| p.ends_with("/text"))
        .map(|(_, t)| t)
        .collect()
}

const LONG: &str = "The quick brown fox jumps over the lazy dog and keeps running far beyond the \
                    edge of the panel, again and again, until the text needs many rows.";

#[test]
fn wrap_keeps_every_word_and_the_width() {
    let r = wrap(LONG, WIDTH);
    assert!(r.len() > 2);
    assert!(r.iter().all(|row| row.chars().count() <= WIDTH), "{r:?}");
    assert_eq!(r.join(" "), LONG);
    // A word longer than a row is cut, never lost.
    assert_eq!(wrap(&"x".repeat(50), WIDTH).concat(), "x".repeat(50));
    assert!(wrap("", WIDTH).is_empty());
    // A zero width is taken as one character, not a hang.
    assert_eq!(wrap("ab", 0), vec!["a", "b"]);
}

#[test]
fn rows_of_ends_a_cut_text_with_dots() {
    let cut = rows_of(LONG, 2);
    assert_eq!(cut.len(), 2);
    assert!(cut[1].ends_with("..."));
    assert!(cut.iter().all(|r| r.chars().count() <= WIDTH));
    assert_eq!(rows_of("short", 2), vec!["short"]);
}

#[test]
fn sentence_adds_an_end_mark_once() {
    assert_eq!(sentence("Where: faces 1, 2", 8), vec!["Where: faces 1, 2."]);
    assert_eq!(sentence("Done!", 8), vec!["Done!"]);
    assert_eq!(sentence("完成。", 8), vec!["完成。"]);
    assert_eq!(sentence(LONG, 2).len(), 2);
}

#[test]
fn row_and_cell_row_name_their_cells() {
    assert_eq!(
        texts(&row("summary", "3", "hi")),
        vec![
            ("/summary/3/id".into(), "summary3".into()),
            ("/summary/3/text".into(), "hi".into())
        ]
    );
    assert_eq!(
        texts(&cell_row("findings", 4, "2|0.7", "hi")),
        vec![
            ("/findings/4/id".into(), "2|0.7".into()),
            ("/findings/4/text".into(), "hi".into())
        ]
    );
}

#[test]
fn summary_rows_keep_their_places() {
    // The score first, the status under it, the rest under the status.
    assert_eq!(STATUS_ROW, SCORE_ROWS);
    assert_eq!(RATING_ROW, STATUS_ROW + STATUS_ROWS);
    let score = score_rows(LONG);
    assert_eq!(score.len(), 2 * SCORE_ROWS);
    assert_eq!(score[0].0, "/summary/0/id");
    let rest = rating_rows(&["a".into(), "b".into()]);
    assert_eq!(rest[0].0, format!("/summary/{RATING_ROW}/id"));
    assert_eq!(
        rest[3],
        (
            format!("/summary/{}/text", RATING_ROW + 1),
            Cell::Text("b".into())
        )
    );
    let status = status_rows(&["s".into()]);
    assert_eq!(
        status[0],
        (
            format!("/summary/{STATUS_ROW}/id"),
            Cell::Text(format!("summary{STATUS_ROW}"))
        )
    );
}

#[test]
fn a_fixed_status_fills_every_row() {
    for t in ["ok", LONG] {
        let cells = status_fixed(t, STATUS_ROWS);
        let l = lines(&cells);
        assert_eq!(l.len(), STATUS_ROWS, "{t}");
        assert!(l.iter().all(|r| r.chars().count() <= WIDTH));
    }
    assert_eq!(lines(&status_fixed("ok", 3)), vec!["ok", "", ""]);
}

#[test]
fn sentence_status_starts_each_sentence_on_its_row_and_adds_no_empty_row() {
    let l = lines(&status_sentences(&["Checked.", "Click a finding."]));
    assert_eq!(l, vec!["Checked.", "Click a finding."]);
}

#[test]
fn a_later_status_fills_its_rows() {
    assert_eq!(lines(&later_status("Short.", 2)), vec!["Short.", ""]);
    let l = lines(&later_status(
        "The design changed since the check. Press Check again to see it now.",
        2,
    ));
    assert_eq!(
        l,
        vec![
            "The design changed since the check.",
            "Press Check again to see it now."
        ]
    );
    assert_eq!(lines(&later_status(LONG, 2)).len(), 2);
}

/// CamCraftLabs#564: a status of three sentences, a rounding message of two long rows included,
/// keeps every word in the three status rows.
#[test]
fn a_later_status_keeps_the_whole_text_in_its_rows() {
    let three = "Added draft for 3 findings. 1 left: no automatic fix. Undo to go back.";
    assert_eq!(
        lines(&later_status(three, 3)),
        vec![
            "Added draft for 3 findings.",
            "1 left: no automatic fix.",
            "Undo to go back."
        ]
    );
    // Four rows by sentence, three rows when broken at spaces: nothing is left out.
    let long = "Rounded the inside corners of 12 findings with R2.5. 1 left: no automatic fix. \
                Undo to go back.";
    let l = lines(&later_status(long, 3));
    assert_eq!(l.len(), 3);
    assert_eq!(l.join(" "), long);
    assert!(l.iter().all(|r| r.chars().count() <= WIDTH));
}

#[test]
fn a_status_after_a_draw_has_no_empty_row() {
    let l = lines(&status_after_draw(
        "Added draft for 1 finding. Undo to go back.",
        3,
    ));
    assert_eq!(l, vec!["Added draft for 1 finding. Undo to go back."]);
    assert!(
        lines(&status_after_draw("Short.", 3))
            .iter()
            .all(|r| !r.is_empty())
    );
}

/// A status that needs more than `rows` rows even when broken at spaces ends its last row with
/// "..." and keeps every row within the panel's width.
#[test]
fn a_status_too_long_for_its_rows_ends_with_dots() {
    let long = "Rounded the inside corners of the part. ".repeat(12);
    for l in [
        lines(&later_status(&long, 3)),
        lines(&status_after_draw(&long, 3)),
    ] {
        assert_eq!(l.len(), 3);
        assert!(l.last().is_some_and(|r| r.ends_with("...")), "{l:?}");
        assert!(l.iter().all(|r| r.chars().count() <= WIDTH), "{l:?}");
    }
}

#[test]
fn a_status_over_another_adds_only_the_rows_the_other_needs() {
    let one = "Checked.";
    let three = "Added draft for 3 findings. 1 left: no automatic fix. Undo to go back.";
    assert_eq!(
        lines(&later_status_over("Short.", &[one], 3)),
        vec!["Short."]
    );
    assert_eq!(
        lines(&later_status_over("Short.", &[one, three], 3)),
        vec!["Short.", "", ""]
    );
    assert_eq!(lines(&later_status_over("Short.", &[], 3)).len(), 3);
    // A text longer than the one before it still shows whole.
    assert_eq!(lines(&later_status_over(three, &[one], 3)).len(), 3);
}

#[test]
fn text_rows_break_each_text() {
    let cells = text_rows("log", &[LONG.to_string(), "two".to_string()]);
    let l = lines(&cells);
    assert_eq!(l.last().map(String::as_str), Some("two"));
    assert_eq!(l.len(), wrap(LONG, WIDTH).len() + 1);
    assert_eq!(cells[0], ("/log/0/id".into(), Cell::Text("log0".into())));
}

#[test]
fn list_rows_keep_the_finding_ids_in_order() {
    let rows = vec![
        ("1|0.4".to_string(), "1. Costly: thin wall".to_string()),
        ("1|0.4|1".to_string(), "Where: face 4.".to_string()),
        ("2|".to_string(), "2. Note".to_string()),
    ];
    let cells = list_rows("findings", &rows);
    assert_eq!(cells.len(), 6);
    assert_eq!(
        cells[2],
        ("/findings/1/id".into(), Cell::Text("1|0.4|1".into()))
    );
    assert_eq!(
        cells[5],
        ("/findings/2/text".into(), Cell::Text("2. Note".into()))
    );
    assert!(list_rows("findings", &[]).is_empty());
}

#[test]
fn small_text_helpers() {
    assert_eq!(severity_word("will_fail"), "Cannot be made as designed");
    assert_eq!(severity_word("unsafe"), "Unsafe");
    assert_eq!(severity_word("costly"), "Costly");
    assert_eq!(severity_word("anything"), "Note");
    assert_eq!(severity_id(&"costly"), "costly");
    assert_eq!(severity_id(&3), "");
    assert_eq!(mm(3.9), "3.9");
    assert_eq!(mm(4.0), "4");
    assert_eq!(mm(25.46), "25.5");
}
