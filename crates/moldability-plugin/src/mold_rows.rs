//! The rows of the tab Mold for the `design.changed` listener (CamCraftLabs#1512): on a design that is not
//! the checked one, a line that says so stands in place of the lines of the check, which a click could not
//! open, and an undo gives them back. The listener can only write over rows, on a small fixed fuel.
//! Provenance: our own code.

use crate::mold_tab::{self, BIND};
use plugin_panel::{Cell, WIDTH, empty_after, item_row, line_rows, wrap};
use serde_json::json;

/// The user storage key of the rows that the panel shows, [`kept`]'s text.
pub const KEY: &str = "mold_rows";

/// [`KEY`]'s value: the rows of the tab among `cells`, one text, which costs the listener little to read.
/// A line has the row's id, its indent and its text. It has at least the rows of the tab before a first
/// check, which stand under the panel when the user comes back from a design without one.
pub fn kept(cells: &[(String, Cell)]) -> String {
    let first = plugin_panel::lines::rows(BIND, &mold_tab::first());
    kept_over(cells, first.len() / 3)
}

/// [`kept`] with at least `least` rows.
pub fn kept_over(cells: &[(String, Cell)], least: usize) -> String {
    let list = format!("/{BIND}/");
    let own = cells.iter().filter(|(path, _)| path.starts_with(&list));
    let own: Vec<&Cell> = own.map(|(_, cell)| cell).collect();
    let row = |c: &[&Cell]| match c {
        [Cell::Text(id), Cell::Text(text), Cell::Integer(indent)] => {
            Some(format!("{id} {indent} {text}"))
        }
        _ => None,
    };
    let mut rows: Vec<String> = own.chunks(3).filter_map(row).collect();
    rows.resize(rows.len().max(least), "m0 0 ".into());
    json!(rows.join("\n")).to_string()
}

/// The cells of the tab over the drawn panel: the line `says` in place of its lines, or with none its own
/// rows again. `kept` is [`KEY`]'s value; a panel of an older version has none and stays as it is.
pub fn over(kept: Option<&str>, says: Option<&str>) -> Vec<(String, Cell)> {
    let kept: Option<String> = kept.and_then(|s| serde_json::from_str(s).ok());
    let Some(kept) = kept else {
        return Vec::new();
    };
    let rows = kept.split('\n');
    if let Some(says) = says {
        let mut out = line_rows(BIND, "m0", &wrap(says, WIDTH));
        empty_after(&mut out, &[(BIND, "text", rows.count())]);
        return out;
    }
    let mut out = Vec::with_capacity(3 * rows.clone().count());
    for (k, row) in rows.enumerate() {
        let mut parts = row.splitn(3, ' ');
        if let (Some(id), Some(indent), Some(text)) = (parts.next(), parts.next(), parts.next()) {
            out.extend(item_row(BIND, k, id, text, indent.parse().unwrap_or(0)));
        }
    }
    out
}
