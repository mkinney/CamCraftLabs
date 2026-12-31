//! The rows of a panel's long tables for a `design.changed` listener (CamCraftLabs#1515): on another design
//! the first page stands over them, with nothing under it, and back on the checked one they stand again
//! as they were. SolidCraft lets a listener write cells and not take a row away, on a small fixed fuel, so a
//! row under the page loses its text alone and keeps its id and indent. Only the rows that a page can
//! write over have theirs kept too.
//! Provenance: our own code.

use crate::Cell;
use crate::rows::{empty_after, path, rows_of};
use crate::unchecked::Rows;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::BTreeMap;

/// The most rows of all the kept tables together. Each row costs the listener fuel, to empty it and to write it
/// again, and SolidCraft v0.76.0 stops a listener at 1,000,000: with so many rows it stays under half of that
/// (the CI measures it). Longer tables are not kept, and stay as they are on another design.
pub const MOST: usize = 200;

/// The most rows that the step into the workspace gives back. That run does the work of both listeners on the
/// fuel of one, and on macOS arm64 a run costs some 325,000 more than on Linux, where the CI measures
/// (docs/decisions/384-listener-fuel-figures.md). A listener gives longer tables back.
pub const MOST_ENTERED: usize = 80;

/// Between the texts of two rows. JSON writes this character as it is, and a line break as two: a text without
/// such pairs is read in one piece.
const NEXT: char = '\u{7f}';

/// One table: its name, the id and the indent of the rows that a page can write over, and every row's
/// text, as one text, which costs the listener little to read.
#[derive(Serialize, Deserialize)]
struct Table<'a>(
    #[serde(borrow)] Cow<'a, str>,
    Vec<(String, Option<i64>)>,
    #[serde(borrow)] Cow<'a, str>,
);

/// Whether `path` is of a cell of the table or list `bind`.
pub fn is_of(path: &str, bind: &str) -> bool {
    let rest = path.strip_prefix('/').and_then(|p| p.strip_prefix(bind));
    rest.is_some_and(|p| p.starts_with('/'))
}

/// The text for the user storage of `tables` among `cells`, the whole panel. Beside the name of each stands
/// the most rows that a page can write into it: the table is kept with at least so many. `None` when they
/// have more than [`MOST`] rows.
pub fn kept(cells: &[(String, Cell)], tables: &[(&str, usize)]) -> Option<String> {
    let rows = tables
        .iter()
        .map(|(bind, page)| rows_of(cells, bind, "text").max(*page));
    if rows.sum::<usize>() > MOST {
        return None;
    }
    let table = |(bind, page): &(&str, usize)| {
        let mut rows: BTreeMap<usize, (String, Option<i64>, String)> = BTreeMap::new();
        for (path, cell) in cells.iter().filter(|(p, _)| is_of(p, bind)) {
            let mut parts = path.rsplit('/');
            let (column, row) = (parts.next(), parts.next().and_then(|k| k.parse().ok()));
            let Some(row) = row.map(|k| rows.entry(k).or_default()) else {
                continue;
            };
            match (column, cell) {
                (Some("id"), Cell::Text(id)) => row.0.clone_from(id),
                (Some("indent"), Cell::Integer(n)) => row.1 = Some(*n),
                (Some("text"), Cell::Text(text)) => row.2.clone_from(text),
                _ => {}
            }
        }
        let last = rows.keys().next_back().map_or(0, |k| k + 1);
        let all = (0..last.max(*page)).map(|k| rows.remove(&k).unwrap_or_default());
        let (mut heads, mut texts) = (Vec::new(), Vec::new());
        for (k, (id, indent, text)) in all.enumerate() {
            if k < *page {
                heads.push((id, indent));
            }
            texts.push(text);
        }
        let texts = texts.join(NEXT.encode_utf8(&mut [0; 4]));
        Table(bind.to_string().into(), heads, texts.into())
    };
    let tables: Vec<Table> = tables.iter().map(table).collect();
    serde_json::to_string(&tables).ok()
}

/// The tables of [`kept`]'s text; none for a text that does not read, as of an older version.
fn read(kept: Option<&str>) -> Option<Vec<Table<'_>>> {
    serde_json::from_str(kept?).ok()
}

/// The cells that give the tables their own rows again, over a page that [`under`] made.
pub fn back(kept: Option<&str>) -> Vec<(String, Cell)> {
    let mut out = Vec::with_capacity(2 * MOST);
    for Table(bind, heads, texts) in read(kept).unwrap_or_default() {
        for (k, (id, indent)) in heads.into_iter().enumerate() {
            out.push((path(&bind, k, "id"), Cell::Text(id)));
            // A table without levels has none; the page may have written one.
            let indent = Cell::Integer(indent.unwrap_or(0));
            out.push((path(&bind, k, "indent"), indent));
        }
        let texts = texts.split(NEXT).enumerate();
        out.extend(texts.map(|(k, text)| (path(&bind, k, "text"), Cell::Text(text.into()))));
    }
    out
}

/// How many rows each of `tables` has among `cells`, for the user storage, with the same second number as
/// [`kept`]: all that a page over them needs, so the listener does not read their texts then.
pub fn counts(cells: &[(String, Cell)], tables: &[(&str, usize)]) -> String {
    let rows = tables.iter().copied();
    let rows = rows.map(|(bind, page)| (bind, rows_of(cells, bind, "text").max(page)));
    let rows: Vec<(&str, usize)> = rows.collect();
    serde_json::to_string(&rows).unwrap_or_default()
}

/// Whether the tables have at most [`MOST_ENTERED`] rows together; `counts` is [`counts`]'s text.
pub fn few(counts: &str) -> bool {
    let rows: Vec<(String, usize)> = serde_json::from_str(counts).unwrap_or_default();
    rows.iter().map(|(_, n)| n).sum::<usize>() <= MOST_ENTERED
}

/// `rows` with at least as many in each of `tables` as `counts` says ([`counts`]'s text). Both are emptied in
/// one go then, and a listener does not read the empty rows of the one to find where the other begins
/// (CamCraftLabs#1600).
pub fn at_least(mut rows: Rows, counts: Option<&str>, tables: &[&str]) -> Rows {
    let kept: Option<Vec<(String, usize)>> = counts.and_then(|s| serde_json::from_str(s).ok());
    for (bind, n) in kept.unwrap_or_default() {
        let own = rows.iter_mut().find(|(b, ..)| *b == bind);
        if let Some((.., rows)) = own.filter(|(b, ..)| tables.contains(b)) {
            *rows = n.max(*rows);
        }
    }
    rows
}

/// Adds to `page` the empty texts of every row that `tables` have under it; `counts` is [`counts`]'s text.
pub fn under(page: &mut Vec<(String, Cell)>, counts: Option<&str>, tables: &[&str]) {
    let rows: Option<Vec<(String, usize)>> = counts.and_then(|s| serde_json::from_str(s).ok());
    let rows = rows.unwrap_or_default();
    let own = rows
        .iter()
        .filter(|(bind, _)| tables.contains(&bind.as_str()));
    let left: Vec<_> = own.map(|(bind, n)| (bind.as_str(), "text", *n)).collect();
    empty_after(page, &left);
}
