//! The text of the docked panel (CamCraftLabs#309): short rows that fit the panel's width. A
//! SolidCraft 0.60.2 panel table draws each cell on one line and cuts what does not fit, with
//! every column the same width (`ui-egui` `panel_runtime/plugin.rs`), so the panel uses tables of
//! one column and breaks long sentences into rows here. The severity words are the web page's
//! (machinability-web `findings.js`).
//! Provenance: our own wording and layout against SolidCraft's panel widgets (Apache-2.0), v0.60.2.

use crate::report::Cell;
use machinability::Analysis;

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
/// The first row of the rest of the rating, under the status rows.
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

fn row(bind: &str, id: &str, text: &str) -> Vec<(String, Cell)> {
    vec![
        (
            format!("/{bind}/{id}/id"),
            Cell::Text(format!("{bind}{id}")),
        ),
        (format!("/{bind}/{id}/text"), Cell::Text(text.into())),
    ]
}

/// The status rows under the score: what the last action did, or why it did nothing
/// (CamCraftLabs#309: SolidCraft's message box closes too fast). Always [`STATUS_ROWS`] rows, so
/// a short status replaces every row of a longer one before it. With no rating drawn they are
/// the first rows of the table.
pub fn status(text: &str) -> Vec<(String, Cell)> {
    let mut lines = rows_of(text, STATUS_ROWS);
    lines.resize(STATUS_ROWS, String::new());
    lines
        .iter()
        .enumerate()
        .flat_map(|(i, t)| row("summary", &(STATUS_ROW + i).to_string(), t))
        .collect()
}

/// The page's words for a severity (`will_fail` is "Cannot be made as designed").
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

/// A finding's place, short (CamCraftLabs#309: "faces 10 and 13 at (18, 26, 2)" rather than the
/// face names): the analysis's `edge between face 10 and face 13 at (18.0, 26.0, 2.0)` with the
/// words and the zero decimals left out, at most one row.
pub fn short_place(detail: &str) -> String {
    let mut t = detail
        .replace("edge between face ", "faces ")
        .replace(" and face ", " and ");
    for (long, short) in [(".0,", ","), (".0)", ")")] {
        t = t.replace(long, short);
    }
    rows_of(&t, 1).pop().unwrap_or_default()
}

/// A length for a panel row: at most one decimal, no trailing zero (3.9, 4, 25.5).
pub fn mm(x: f64) -> String {
    let t = format!("{x:.1}");
    t.strip_suffix(".0").map(String::from).unwrap_or(t)
}

/// The rating rows (CamCraftLabs#309: the score summary in a few short rows above the
/// findings): the score and verdict above the status, then the setups and material, the part.
pub fn rating(a: &Analysis, bodies: &[String], faces: usize) -> Vec<(String, Cell)> {
    summary_rows(&rating_lines(a, bodies, faces))
}

/// The lines of [`rating`], kept with the list so that a click draws them again: the score
/// sentence whole, then the rows of the rest.
pub fn rating_lines(a: &Analysis, bodies: &[String], faces: usize) -> Vec<String> {
    let s = a.bbox_size;
    let sentences = [
        format!("Score {:.0} of 100: {}.", a.score, a.verdict),
        format!(
            "{}. {} (score x {:.2}).",
            a.setups_text, a.material, a.material_factor
        ),
        format!(
            "{}: {} x {} x {} mm, {faces} faces.",
            bodies.join(", "),
            mm(s[0]),
            mm(s[1]),
            mm(s[2])
        ),
    ];
    let [score, rest @ ..] = sentences;
    // The tools that are no finding (CamCraftLabs#425): a stock chamfer tool for each chamfer,
    // the tool and its passes only ("90 deg chamfer mill from the top, 1 pass per edge").
    let tools = a.tools.iter().map(|t| {
        let short = t.text.split(": ").next().unwrap_or(&t.text);
        format!("{}: {short}.", t.rule_id)
    });
    std::iter::once(score)
        .chain(rest.into_iter().chain(tools).flat_map(|t| rows_of(&t, 2)))
        .collect()
}

/// The cells of the rating `lines` ([`rating_lines`]): the score sentence in the first rows, so
/// it shows without scrolling (CamCraftLabs#384), and the rest under the status rows.
pub fn summary_rows(lines: &[String]) -> Vec<(String, Cell)> {
    let Some((score, rest)) = lines.split_first() else {
        return Vec::new();
    };
    // A panel that 0.2.0 kept stored the score sentence already broken into rows (at most two,
    // the last ending "..."), so its first line does not end the sentence. Join it again, or a
    // click after the upgrade shows the second half under the status (review of
    // CamCraftLabs#389). The whole sentence always ends with "." (`rating_lines`).
    let (score, rest) = match rest.split_first() {
        Some((second, after)) if score.starts_with("Score ") && !score.ends_with('.') => {
            (format!("{score} {second}"), after)
        }
        _ => (score.clone(), rest),
    };
    let mut out: Vec<(String, Cell)> = rows_of(&score, SCORE_ROWS)
        .into_iter()
        .enumerate()
        .flat_map(|(i, t)| row("summary", &i.to_string(), &t))
        .collect();
    out.extend(rating_rows(rest));
    out
}

/// The cells of the summary rows `lines`, one each, under the status rows.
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
