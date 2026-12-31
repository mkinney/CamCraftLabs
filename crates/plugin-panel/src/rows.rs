//! The rows of the panel's tables (CamCraftLabs#309, #384, #564, #575): short rows that fit the
//! panel's width, the rows of the status table, and the findings list. A
//! SolidCraft 0.60.2 panel table draws each cell on one line and cuts what does not fit, with
//! every column the same width (`ui-egui` `panel_runtime/plugin.rs`), so the panels use tables of
//! one column and break long sentences into rows here. The severity words are the machinability
//! web page's (machinability-web `findings.js`).
//! Provenance: our own wording and layout against SolidCraft's panel widgets (Apache-2.0), v0.60.2.

use crate::Cell;
use crate::width::{cut, words};

/// The most columns of one panel row (width.rs): what a table shows in a panel of 250 points, the
/// width that SolidCraft v0.75.0 gives the panel of a plugin's workspace (CamCraftLabs#1498). A
/// plugin cannot ask for another width.
pub const WIDTH: usize = 28;
/// The columns that one level of a row's `indent` takes: 14 points.
const INDENT: usize = 3;
/// The list of the status, under the buttons of each tab: what the last action did, or why it did
/// nothing. SolidCraft v0.75.0 squeezes the last table of a panel to two rows when the one above it is
/// long, and gives each one above the last at least four table rows, so the status stands above.
pub const STATUS: &str = "status";
/// The rows that the status always has: SolidCraft writes "No rows yet." in a list without one. An
/// empty row more would push the step under it out of sight at 1280 x 720 (CamCraftLabs#1498).
pub const STATUS_LEAST: usize = 1;
/// The rows that a status is written for; a longer one takes the rows it needs, and none is cut.
pub const STATUS_ROWS: usize = 5;

/// The columns of a row that is indented by `indent` levels.
pub const fn room(indent: i64) -> usize {
    let taken = indent.unsigned_abs() as usize * INDENT;
    WIDTH.saturating_sub(taken)
}

/// `text` broken into rows of at most `width` columns ([`crate::width::of`]), at spaces where it
/// can; a word longer than a row is cut. Each character is measured once: the `design.changed`
/// listener breaks its texts here on a fixed fuel, in every language (CamCraftLabs#1504).
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut rows = Vec::new();
    // The row so far and its columns.
    let (mut row, mut used) = (String::new(), 0);
    for (word, wide) in words(text) {
        let (heads, tail, wide) = cut(word, wide, width);
        // A cut word starts on a row of its own.
        if !row.is_empty() && (!heads.is_empty() || used + 1 + wide > width) {
            rows.push(std::mem::take(&mut row));
        }
        rows.extend(heads.into_iter().map(String::from));
        if row.is_empty() {
            used = 0;
        } else {
            row.push(' ');
            used += 1;
        }
        if row.capacity() == 0 {
            // Room for the whole row at once, so that it does not grow word by word.
            row.reserve(width.min(WIDTH) + tail.len());
        }
        row.push_str(tail);
        used += wide;
    }
    if !row.is_empty() {
        rows.push(row);
    }
    rows
}

/// How many rows [`wrap`] breaks `text` into, without making them (CamCraftLabs#1538).
pub fn row_count(text: &str, width: usize) -> usize {
    let width = width.max(1);
    // The rows, and the columns of the last one.
    let (mut rows, mut used) = (0, 0);
    for (word, wide) in words(text) {
        let (heads, _, wide) = cut(word, wide, width);
        if rows > 0 && heads.is_empty() && used + 1 + wide <= width {
            used += 1 + wide;
        } else {
            rows += heads.len() + 1;
            used = wide;
        }
    }
    rows
}

/// The two cells of row `id` of table `bind`, whose row id is the table's name and the row's
/// (`summary3`).
pub fn row(bind: &str, id: &str, text: &str) -> [(String, Cell); 2] {
    [
        (
            format!("/{bind}/{id}/id"),
            Cell::Text(format!("{bind}{id}")),
        ),
        (format!("/{bind}/{id}/text"), Cell::Text(text.into())),
    ]
}

/// The path of the cell `column` in row `k` of `bind`. No `format!`: a page has a path for each of its
/// cells, and the `design.changed` listener draws it on a small fixed fuel (CamCraftLabs#1538).
pub(crate) fn path(bind: &str, k: usize, column: &str) -> String {
    fn number(out: &mut String, k: usize) {
        if k > 9 {
            number(out, k / 10);
        }
        out.push(char::from(b'0' + (k % 10) as u8));
    }
    let mut out = String::with_capacity(bind.len() + column.len() + 8);
    out.push('/');
    out.push_str(bind);
    out.push('/');
    number(&mut out, k);
    out.push('/');
    out.push_str(column);
    out
}

/// Empty texts in the `column` of the `rows` of `bind`. A listener writes hundreds of them, so what ten rows
/// share is made once, and each path is two pieces (CamCraftLabs#1600).
pub(crate) fn empty_rows(
    bind: &str,
    column: &str,
    rows: std::ops::Range<usize>,
) -> impl Iterator<Item = (String, Cell)> {
    // "/findings/12" and "3/text".
    let ends: Vec<String> = (0..10).map(|k| path("", k, column).split_off(2)).collect();
    let ten = move |tens: usize, bind: &str, column: &str| {
        let mut head = path(bind, tens * 10, column);
        head.truncate(head.len() - column.len() - 2);
        head
    };
    let (bind, column) = (bind.to_string(), column.to_string());
    let (mut head, mut tens) = (String::new(), None);
    rows.map(move |k| {
        if tens != Some(k / 10) {
            tens = Some(k / 10);
            head = ten(k / 10, &bind, &column);
        }
        let end = ends.get(k % 10).map_or("", String::as_str);
        ([head.as_str(), end].concat(), Cell::Text(String::new()))
    })
}

/// The two cells of row `k` of table `bind` with the row id `id` (a finding's, which a click
/// gives back).
pub fn cell_row(bind: &str, k: usize, id: &str, text: impl Into<String>) -> [(String, Cell); 2] {
    [
        (path(bind, k, "id"), Cell::Text(id.into())),
        (path(bind, k, "text"), Cell::Text(text.into())),
    ]
}

/// The cells of the list `bind`: a list row is one cell, its `label`.
pub fn label_rows<T: Into<String>>(
    bind: &str,
    lines: impl IntoIterator<Item = T>,
) -> Vec<(String, Cell)> {
    let lines = lines.into_iter().enumerate();
    lines
        .map(|(i, t)| (path(bind, i, "label"), Cell::Text(t.into())))
        .collect()
}

/// The cells of the status `lines`, one row each, and empty rows up to [`STATUS_LEAST`].
pub fn status_rows(mut lines: Vec<String>) -> Vec<(String, Cell)> {
    lines.resize(lines.len().max(STATUS_LEAST), String::new());
    label_rows(STATUS, lines)
}

/// The lists under the status that say what the buttons of a tab do now, or why one is grey
/// (CamCraftLabs#1498): in the tabs Fix, All and Mold. SolidCraft keeps the scroll of a table when its
/// rows change, so such a line in the table can be out of sight; a list has no scroll of its own.
pub const SAY_FIX: &str = "say-fix";
pub const SAY_ALL: &str = "say-all";
pub const SAY_MOLD: &str = "say-mold";

/// The cells of the list `bind` with `texts`, each from the start of a row, then empty rows up to `rows`
/// (at least one): over a list of at most `rows` rows that was not cleared.
pub fn say_rows<S: AsRef<str>>(bind: &str, texts: &[S], rows: usize) -> Vec<(String, Cell)> {
    let lines = texts.iter().flat_map(|t| wrap(t.as_ref(), WIDTH));
    let mut lines: Vec<String> = lines.collect();
    lines.resize(lines.len().max(rows).max(1), String::new());
    label_rows(bind, lines)
}

/// The status `text` in all the rows it needs, then empty rows up to `rows`: it replaces every row of
/// a status of at most `rows` rows before it. Nothing is cut.
pub fn status_over(text: &str, rows: usize) -> Vec<(String, Cell)> {
    let mut lines = wrap(text, WIDTH);
    lines.resize(lines.len().max(rows), String::new());
    status_rows(lines)
}

/// A status of `sentences`, each from the start of a row (CamCraftLabs#564), for a panel cleared
/// first: no more rows than it needs, but for the least.
pub fn status_sentences(sentences: &[&str]) -> Vec<(String, Cell)> {
    let lines: Vec<String> = sentences.iter().flat_map(|t| wrap(t, WIDTH)).collect();
    status_rows(lines)
}

/// The rows of a status `text`: `text` on one row when it fits, else each sentence from the start of a
/// row; when that needs more than `rows`, the text broken at spaces only (CamCraftLabs#564). Nothing
/// is cut.
pub fn status_lines(text: &str, rows: usize) -> Vec<String> {
    let lines = wrap(text, WIDTH);
    // One sentence is broken the same way.
    if lines.len() > 1 && text.contains(". ") {
        let by_sentence: Vec<String> = text
            .split_inclusive(". ")
            .flat_map(|s| wrap(s.trim(), WIDTH))
            .collect();
        if by_sentence.len() <= rows {
            return by_sentence;
        }
    }
    lines
}

/// How many rows [`status_lines`] breaks `text` into, without making them (CamCraftLabs#1512).
fn status_count(text: &str, rows: usize) -> usize {
    let lines = row_count(text, WIDTH);
    if lines > 1 && text.contains(". ") {
        let sentences = text.split_inclusive(". ");
        let by_sentence = sentences.map(|s| row_count(s.trim(), WIDTH)).sum();
        if by_sentence <= rows {
            return by_sentence;
        }
    }
    lines
}

/// A status drawn over the panel without clearing it: [`status_lines`], then empty rows up to
/// `rows`, so it replaces every row of a status of at most `rows` rows before it.
pub fn later_status(text: &str, rows: usize) -> Vec<(String, Cell)> {
    later_status_over(text, &[], rows)
}

/// A status drawn over the status rows that show one of `shown` (the texts the panel can show
/// now): [`status_lines`], then empty rows up to the most rows any of `shown` needs. It replaces
/// every row of the status before it and adds no row that was empty before
/// (CamCraftLabs#564). With `shown` empty (the panel's status is not known) it fills `rows`.
pub fn later_status_over(text: &str, shown: &[&str], rows: usize) -> Vec<(String, Cell)> {
    let mut lines = status_lines(text, rows);
    // The text itself is often one of them, and one is often there twice: each is counted once.
    let again = |k: usize, t: &str| t == text || shown.iter().take(k).any(|x| *x == t);
    let others = shown.iter().enumerate().filter(|(k, t)| !again(*k, t));
    let before = others.map(|(_, t)| status_count(t, rows)).max();
    let before = before.or((!shown.is_empty()).then_some(0));
    lines.resize(lines.len().max(before.unwrap_or(rows)), String::new());
    status_rows(lines)
}

/// Adds empty rows to `cells` for a panel that may still show `left` and cannot be cleared, as in a
/// listener, which may only call `set-data` (CamCraftLabs#1498). `left` has each table or list once, as
/// (name, column, rows); the column is `text` for a table and `label` for a list. The listener has
/// little fuel, so `cells` is read once for all of them (CamCraftLabs#1538).
pub fn empty_after(cells: &mut Vec<(String, Cell)>, left: &[(&str, &str, usize)]) {
    let mut have = vec![0; left.len()];
    // The rows of a table stand together: the next cell is mostly of the same one.
    let mut at = 0;
    for (path, _) in cells.iter() {
        let own = |(bind, ..): &(&str, &str, usize)| {
            let rest = path.strip_prefix('/').and_then(|p| p.strip_prefix(*bind));
            rest.is_some_and(|p| p.starts_with('/'))
        };
        if !left.get(at).is_some_and(own) {
            let Some(other) = left.iter().position(own) else {
                continue;
            };
            at = other;
        }
        if let (Some((_, column, _)), Some(row)) = (left.get(at), have.get_mut(at)) {
            *row += usize::from(path.ends_with(*column));
        }
    }
    for ((bind, column, rows), row) in left.iter().zip(have) {
        if row < *rows {
            cells.extend(empty_rows(bind, column, row..*rows));
        }
    }
}

/// How many rows `cells` has in the table or list `bind` with the text column `column`, for
/// [`empty_after`].
pub fn rows_of(cells: &[(String, Cell)], bind: &str, column: &str) -> usize {
    let own = |path: &str| {
        let rest = path.strip_prefix('/').and_then(|p| p.strip_prefix(bind));
        rest.is_some_and(|p| p.starts_with('/') && p.ends_with(column))
    };
    cells.iter().filter(|(path, _)| own(path)).count()
}

/// A status drawn over a panel that was cleared and drawn just before (after a fix): the rows of
/// [`status_lines`].
pub fn status_after_draw(text: &str, rows: usize) -> Vec<(String, Cell)> {
    status_rows(status_lines(text, rows))
}

/// The rows of a table of one text column, each sentence of `texts` broken into rows.
pub fn text_rows(bind: &str, texts: &[String]) -> Vec<(String, Cell)> {
    texts
        .iter()
        .flat_map(|t| wrap(t, WIDTH))
        .enumerate()
        .flat_map(|(i, t)| row(bind, &i.to_string(), &t))
        .collect()
}

/// The cells of a findings list: one row per (row id, text) of `rows`, in order. Rows that
/// share an id are one finding: a click on any of them is a click on it.
pub fn list_rows(bind: &str, rows: &[(String, String)]) -> Vec<(String, Cell)> {
    rows.iter()
        .enumerate()
        .flat_map(|(k, (id, text))| cell_row(bind, k, id, text.as_str()))
        .collect()
}

/// A text of a list with levels: its row id, and how far it is indented.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub text: String,
    pub indent: i64,
}

impl Item {
    pub fn new(id: impl Into<String>, text: impl Into<String>, indent: i64) -> Item {
        Item {
            id: id.into(),
            text: text.into(),
            indent,
        }
    }
}

/// The cells of the list `items` in the table `bind`, three for each row. A text that is longer than
/// its row goes on in the next one, which has the same id and indent: no text is cut, and a click on
/// either row is a click on the same thing.
pub fn item_rows(bind: &str, items: &[Item]) -> Vec<(String, Cell)> {
    let rows = items.iter().flat_map(|i| {
        let lines = wrap(&i.text, room(i.indent)).into_iter();
        lines.map(move |line| (i, line))
    });
    let cells = |(k, (i, line)): (usize, (&Item, String))| item_row(bind, k, &i.id, line, i.indent);
    rows.enumerate().flat_map(cells).collect()
}

/// The three cells of row `k` of a list with levels.
pub fn item_row(
    bind: &str,
    k: usize,
    id: &str,
    line: impl Into<String>,
    indent: i64,
) -> [(String, Cell); 3] {
    let [id, text] = cell_row(bind, k, id, line);
    [id, text, (path(bind, k, "indent"), Cell::Integer(indent))]
}

/// [`item_rows`] of texts without an indent that are broken into `lines` already, all with the row id
/// `id`: a listener that shows one text in more than one table breaks it once (CamCraftLabs#1538).
pub fn line_rows(bind: &str, id: &str, lines: &[String]) -> Vec<(String, Cell)> {
    let lines = lines.iter().map(String::as_str).enumerate();
    lines
        .flat_map(|(k, line)| item_row(bind, k, id, line, 0))
        .collect()
}

/// The machinability web page's words for a severity (`will_fail` is "Cannot be made as
/// designed").
pub fn severity_word(id: &str) -> &'static str {
    match id {
        "unsafe" => "Unsafe",
        "will_fail" => "Cannot be made as designed",
        "costly" => "Costly",
        _ => "Note",
    }
}

/// The severity id of the shared findings form (`will_fail`, `costly` ...), from its JSON form.
pub fn severity_id(s: &impl serde::Serialize) -> String {
    serde_json::to_value(s)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or_default()
}

/// A length for a panel row: at most one decimal, no trailing zero (3.9, 4, 25.5).
pub fn mm(x: f64) -> String {
    let t = format!("{x:.1}");
    t.strip_suffix(".0").map(String::from).unwrap_or(t)
}
