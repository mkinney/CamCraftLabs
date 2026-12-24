//! The rows of the panel's tables (CamCraftLabs#309, #384, #564, #575): short rows that fit the
//! panel's width, the summary table's score, status and rating rows, and the findings list. A
//! SolidCraft 0.60.2 panel table draws each cell on one line and cuts what does not fit, with
//! every column the same width (`ui-egui` `panel_runtime/plugin.rs`), so the panels use tables of
//! one column and break long sentences into rows here. The severity words are the machinability
//! web page's (machinability-web `findings.js`).
//! Provenance: our own wording and layout against SolidCraft's panel widgets (Apache-2.0), v0.60.2.

use crate::Cell;

/// The most characters of one panel row: about what the side panel shows at its opening width.
pub const WIDTH: usize = 44;
/// The rows of the score sentence, the first rows of the summary table (CamCraftLabs#384):
/// SolidCraft 0.60.2 gives a table with more widgets under it only what they leave, about three
/// rows, and scrolls the rest (`ui-egui` `panel_runtime/plugin.rs` `above`), so the score that
/// came after the three status rows was hidden.
pub const SCORE_ROWS: usize = 2;
/// The first status row, under the score.
pub const STATUS_ROW: usize = SCORE_ROWS;
/// The status rows under the score; a longer status ends with "..." and its whole text is in
/// the run log.
pub const STATUS_ROWS: usize = 3;
/// The first row of the rest of the summary, under the status rows.
pub const RATING_ROW: usize = STATUS_ROW + STATUS_ROWS;

/// `text` broken into rows of at most `width` characters, at spaces where it can; a word longer
/// than a row is cut.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut rows = Vec::new();
    let mut row = String::new();
    for word in text.split_whitespace() {
        let mut word = word.to_string();
        while word.chars().count() > width {
            if !row.is_empty() {
                rows.push(std::mem::take(&mut row));
            }
            let head: String = word.chars().take(width).collect();
            word = word.chars().skip(width).collect();
            rows.push(head);
        }
        let need = row.chars().count() + usize::from(!row.is_empty()) + word.chars().count();
        if !row.is_empty() && need > width {
            rows.push(std::mem::take(&mut row));
        }
        if !row.is_empty() {
            row.push(' ');
        }
        row.push_str(&word);
    }
    if !row.is_empty() {
        rows.push(row);
    }
    rows
}

/// `text` in at most `max` rows; the last row ends with "..." when text was left out.
pub fn rows_of(text: &str, max: usize) -> Vec<String> {
    let mut rows = wrap(text, WIDTH);
    if rows.len() > max {
        rows.truncate(max);
        if let Some(last) = rows.last_mut() {
            let keep: String = last.chars().take(WIDTH.saturating_sub(3)).collect();
            *last = format!("{}...", keep.trim_end());
        }
    }
    rows
}

/// `text` as a sentence (a "." added when it has no end mark), in the rows it needs, at most
/// `max`.
pub fn sentence(text: &str, max: usize) -> Vec<String> {
    let end = if text.ends_with(['.', '!', '?', '。', '！', '？']) {
        ""
    } else {
        "."
    };
    rows_of(&format!("{text}{end}"), max)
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

/// The two cells of row `k` of table `bind` with the row id `id` (a finding's, which a click
/// gives back).
pub fn cell_row(bind: &str, k: usize, id: &str, text: &str) -> [(String, Cell); 2] {
    [
        (format!("/{bind}/{k}/id"), Cell::Text(id.into())),
        (format!("/{bind}/{k}/text"), Cell::Text(text.into())),
    ]
}

/// The cells of the score sentence `text` in the first rows of the summary table, at most
/// [`SCORE_ROWS`], so it shows without scrolling (CamCraftLabs#384).
pub fn score_rows(text: &str) -> Vec<(String, Cell)> {
    rows_of(text, SCORE_ROWS)
        .iter()
        .enumerate()
        .flat_map(|(i, t)| row("summary", &i.to_string(), t))
        .collect()
}

/// The cells of the status `lines`, one row each from [`STATUS_ROW`] on.
pub fn status_rows(lines: &[String]) -> Vec<(String, Cell)> {
    lines
        .iter()
        .enumerate()
        .flat_map(|(i, t)| row("summary", &(STATUS_ROW + i).to_string(), t))
        .collect()
}

/// A status of always `rows` rows: `text` in at most `rows` rows (the last ending "..." when
/// text was left out), then empty rows, so a short status replaces every row of a longer one
/// before it.
pub fn status_fixed(text: &str, rows: usize) -> Vec<(String, Cell)> {
    let mut lines = rows_of(text, rows);
    lines.resize(rows, String::new());
    status_rows(&lines)
}

/// A status of `sentences`, each from the start of a row, and no empty row (CamCraftLabs#564):
/// for a panel cleared first, so the status takes only the rows it needs.
pub fn status_sentences(sentences: &[&str]) -> Vec<(String, Cell)> {
    let lines: Vec<String> = sentences.iter().flat_map(|t| wrap(t, WIDTH)).collect();
    status_rows(&lines)
}

/// The rows of a status `text` that is drawn later, at most `rows`: `text` on one row when it
/// fits, else each sentence from the start of a row; when that needs more than `rows`, the text
/// broken at spaces only; when that is still too long, it ends with "..." (CamCraftLabs#564).
pub fn status_lines(text: &str, rows: usize) -> Vec<String> {
    let mut lines = wrap(text, WIDTH);
    if lines.len() > 1 {
        let by_sentence: Vec<String> = text
            .split_inclusive(". ")
            .flat_map(|s| wrap(s.trim(), WIDTH))
            .collect();
        if by_sentence.len() <= rows {
            lines = by_sentence;
        }
    }
    if lines.len() > rows {
        lines = rows_of(text, rows);
    }
    lines
}

/// A status drawn over the panel without clearing it: [`status_lines`], then empty rows up to
/// `rows`, so it replaces every row of the status before it.
pub fn later_status(text: &str, rows: usize) -> Vec<(String, Cell)> {
    let mut lines = status_lines(text, rows);
    lines.resize(rows, String::new());
    status_rows(&lines)
}

/// A status drawn over the status rows that show one of `shown` (the texts the panel can show
/// now): [`status_lines`], then empty rows up to the most rows any of `shown` needs, at most
/// `rows`. It replaces every row of the status before it and adds no row that was empty before
/// (CamCraftLabs#564). With `shown` empty (the panel's status is not known) it fills `rows`.
pub fn later_status_over(text: &str, shown: &[&str], rows: usize) -> Vec<(String, Cell)> {
    let mut lines = status_lines(text, rows);
    let before = match shown {
        [] => rows,
        _ => shown
            .iter()
            .map(|t| status_lines(t, rows).len())
            .max()
            .unwrap_or(rows),
    };
    if lines.len() < before {
        lines.resize(before, String::new());
    }
    status_rows(&lines)
}

/// A status drawn over a panel that was cleared and drawn just before (after a fix): the rows of
/// [`status_lines`] and no empty row. It replaces the check's one status row.
pub fn status_after_draw(text: &str, rows: usize) -> Vec<(String, Cell)> {
    status_rows(&status_lines(text, rows))
}

/// The cells of the summary rows `lines`, one each, under the status rows ([`RATING_ROW`] on).
pub fn rating_rows(lines: &[String]) -> Vec<(String, Cell)> {
    lines
        .iter()
        .enumerate()
        .flat_map(|(i, t)| row("summary", &(RATING_ROW + i).to_string(), t))
        .collect()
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
        .flat_map(|(k, (id, text))| cell_row(bind, k, id, text))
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
