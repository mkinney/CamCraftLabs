//! The shared panel rows (CamCraftLabs#575): wrapping to the panel's width, the summary table's
//! status rows, the findings list and the small text helpers.
//! Provenance: our own tests.

use plugin_panel::{
    Cell, Item, SAY_ALL, SAY_FIX, STATUS_LEAST, WIDTH, cell_row, item_rows, later_status,
    later_status_over, list_rows, mm, room, row, say_rows, severity_id, severity_word,
    status_after_draw, status_over, status_rows, status_sentences, text_rows, wrap,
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

/// The texts of the `/text` cells of a table or of the `/label` cells of the status, in order.
fn lines(cells: &[(String, Cell)]) -> Vec<String> {
    texts(cells)
        .into_iter()
        .filter(|(p, _)| p.ends_with("/text") || p.ends_with("/label"))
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
    // A Chinese or Japanese word too, by its columns, and the next word goes on behind its end.
    assert_eq!(wrap("x a長b長c d", 4), ["x", "a長b", "長c", "d"]);
    // A zero width is taken as one character, not a hang.
    assert_eq!(wrap("ab", 0), vec!["a", "b"]);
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
fn a_status_starts_each_sentence_on_its_row_and_is_never_without_a_row() {
    let l = lines(&status_sentences(&["Checked.", "Click a finding."]));
    assert_eq!(l, ["Checked.", "Click a finding."]);
    // SolidCraft writes "No rows yet." in a list without a row.
    assert_eq!(lines(&status_sentences(&[])), [""]);
    assert_eq!(lines(&say_rows(SAY_FIX, &[""; 0], 0)), [""]);
}

/// What the buttons do goes over a longer one that the listener cannot clear.
#[test]
fn what_the_buttons_do_goes_over_the_rows_before_it() {
    let cells = say_rows(SAY_ALL, &["Fix chosen: grey.", LONG], 0);
    let long = lines(&cells);
    assert_eq!(cells[0].0, "/say-all/0/label");
    assert_eq!(long[0], "Fix chosen: grey.");
    assert_eq!(long[1..].join(" "), LONG);
    let after = lines(&say_rows(SAY_ALL, &["Press Check part first"], long.len()));
    assert_eq!(after.len(), long.len());
    assert!(after[1..].iter().all(String::is_empty), "{after:?}");
}

const THREE: &str = "Added draft for 3 findings. 1 left: no automatic fix. Undo to go back.";

/// Window test of #1498: a status keeps every word, however long it is.
#[test]
fn no_status_loses_its_end() {
    let long = "Rounded the inside corners of the part. ".repeat(12);
    let long = long.trim();
    for (text, rows) in [("ok", 3), (THREE, 3), (LONG, 2), (long, 3)] {
        let after = [
            status_over(text, rows),
            later_status(text, rows),
            later_status_over(text, &["Checked."], rows),
            status_after_draw(text, rows),
        ];
        for cells in after {
            let l = lines(&cells);
            assert!(l.iter().all(|r| r.chars().count() <= WIDTH), "{l:?}");
            assert_eq!(l.join(" ").trim_end(), text);
        }
    }
}

#[test]
fn a_status_replaces_every_row_of_the_one_before_it() {
    assert_eq!(lines(&status_over("ok", 3)), ["ok", "", ""]);
    assert_eq!(lines(&later_status("Short.", 4)), ["Short.", "", "", ""]);
    let before = lines(&status_after_draw(LONG, 5)).len();
    assert!(before > STATUS_LEAST);
    let over = |shown: &[&str]| lines(&later_status_over("Short.", shown, 5)).len();
    // The table under the status does not move from one short status to the next.
    assert_eq!(over(&["Checked."]), STATUS_LEAST);
    assert_eq!(over(&["Checked.", LONG]), before);
    assert_eq!(over(&[]), 5, "the status before is not known");
    let rows = lines(&status_after_draw(THREE, 5));
    assert!(
        rows.iter().all(|r| !r.is_empty()),
        "no empty row after a draw"
    );
    // Each sentence starts a row when there is room for it (#564).
    assert!(rows.contains(&"Undo to go back.".to_string()), "{rows:?}");
}

/// A list with levels: a long text goes on in the next row, which is the same click.
#[test]
fn no_row_of_a_list_is_wider_than_its_level_leaves() {
    let items = [Item::new("a", LONG, 0), Item::new("b", LONG, 2)];
    let cells = item_rows("findings", &items);
    let l = lines(&cells);
    assert_eq!(cells.len(), 3 * l.len());
    let first = wrap(LONG, room(0)).len();
    assert_eq!(l[..first].join(" "), LONG);
    assert_eq!(l[first..].join(" "), LONG);
    assert!(l[first..].iter().all(|r| r.chars().count() <= room(2)));
    assert!(room(2) < room(1) && room(1) < WIDTH);
    let id = |k: usize| cells[3 * k].1.clone();
    assert_eq!(id(first - 1), Cell::Text("a".into()));
    assert_eq!(id(first), Cell::Text("b".into()));
    assert_eq!(cells[3 * first + 2].1, Cell::Integer(2));
    let status = status_rows(&["s".into()]);
    assert_eq!(
        status[0],
        ("/status/0/label".into(), Cell::Text("s".into()))
    );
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

/// Rows that were broken before are the same cells, also from row 10 and row 100 on.
#[test]
fn lines_that_are_broken_already_give_the_same_rows() {
    let long = LONG.repeat(20);
    let items = [
        Item::new("a", "Short.", 0),
        Item::new("a", long.as_str(), 0),
    ];
    let broken: Vec<String> = ["Short.", &long]
        .iter()
        .flat_map(|t| wrap(t, WIDTH))
        .collect();
    assert!(broken.len() > 100);
    let cells = plugin_panel::line_rows("step", "a", &broken);
    assert_eq!(cells, item_rows("step", &items));
    assert_eq!(cells[3 * 9].0, "/step/9/id");
    assert_eq!(cells[3 * 10 + 1].0, "/step/10/text");
    assert_eq!(cells[3 * 100 + 2].0, "/step/100/indent");
}

/// A listener cannot clear the panel: the rows that a longer table left beyond the new ones are made empty.
#[test]
fn the_rows_that_are_left_over_are_made_empty() {
    let mut new = plugin_panel::text_rows("step", &["new".into()]);
    // A list whose name starts the same is another one.
    new.extend(say_rows("step-say", &["one", "two"], 0));
    let mut out = new.clone();
    let left = [("status", "label", 0), ("step", "text", 3)];
    plugin_panel::empty_after(&mut out, &left);
    assert_eq!(out[..new.len()], new);
    let empty = |path: &str| (path.to_string(), String::new());
    let left = texts(&out[new.len()..]);
    assert_eq!(left, [empty("/step/1/text"), empty("/step/2/text")]);
    let mut same = new.clone();
    let left = [("step", "text", 1), ("step-say", "label", 2)];
    plugin_panel::empty_after(&mut same, &left);
    assert_eq!(same, new);
}

/// Counted rows are the rows that the text is broken into, with cut words and wide characters too.
#[test]
fn rows_are_counted_as_they_are_broken() {
    let (word, wide) = ("x".repeat(65), "長".repeat(40));
    let mixed = format!("a {word} b {wide} c {LONG}");
    for text in ["", "  ", "One.", LONG, &word, &wide, &mixed] {
        for width in [0, 1, 2, 7, WIDTH] {
            let rows = plugin_panel::row_count(text, width);
            assert_eq!(rows, wrap(text, width).len(), "{text:?} at {width}");
        }
    }
}

/// The counted rows of a tab are the rows its cells build (CamCraftLabs#1512): the listeners
/// count a tab's rows without building its cells.
#[test]
fn the_counted_rows_of_a_tab_are_the_rows_its_cells_build() {
    use plugin_panel::lines::{Tab, TabLine, row_count, rows};
    let tabs = [
        Tab::default(),
        Tab {
            lines: vec![TabLine::heading("A heading"), TabLine::new(LONG, LONG)],
            open: None,
        },
        Tab {
            lines: vec![TabLine::heading("A heading"), TabLine::new(LONG, LONG)],
            open: Some(1),
        },
    ];
    for tab in tabs {
        let built = rows("m", &tab)
            .iter()
            .filter(|(p, _)| p.ends_with("/id"))
            .count();
        assert_eq!(row_count(&tab), built, "{tab:?}");
    }
}
