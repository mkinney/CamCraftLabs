//! A tab of lines whose full text a click opens, for both plugins: the page of **Make it**
//! (CamCraftLabs#1295) and the steps of **Make mold**. A line with more to open starts with "+", an
//! open one with "-"; a heading has no sign, because a click on it does nothing. The row ids
//! are `m<n>`, which no other table of the panels uses.
//! Provenance: our own layout.

use crate::Cell;
use crate::rows::{self, Item, item_rows};
use serde::{Deserialize, Serialize};

/// The tab as the panel keeps it: its lines, and the one that is open.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Tab {
    pub lines: Vec<TabLine>,
    #[serde(default)]
    pub open: Option<usize>,
}

/// A line of the tab; a heading has no `why`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TabLine {
    pub text: String,
    #[serde(default)]
    pub why: Option<String>,
}

impl TabLine {
    pub fn heading(text: impl Into<String>) -> TabLine {
        TabLine {
            text: text.into(),
            why: None,
        }
    }

    pub fn new(text: impl Into<String>, why: impl Into<String>) -> TabLine {
        TabLine {
            text: text.into(),
            why: Some(why.into()),
        }
    }
}

/// The line that a click in the tab names. None for a row of another table.
pub fn line_of(row: &str) -> Option<usize> {
    row.strip_prefix('m')?.parse().ok()
}

/// The tab after a click on line `n`: its text opens, or closes when it was open. A heading and a
/// line that is not there change nothing.
pub fn clicked(tab: &Tab, n: usize) -> Tab {
    let mut out = tab.clone();
    if tab.lines.get(n).is_some_and(|l| l.why.is_some()) {
        out.open = (tab.open != Some(n)).then_some(n);
    }
    out
}

/// The cells of the table `bind` for one sentence, whose rows have the id `id`.
pub fn note(bind: &str, id: &str, text: &str) -> Vec<(String, Cell)> {
    item_rows(bind, &[Item::new(id, text, 0)])
}

/// The items of the tab in the table's order: one for each line, and the full text of the open
/// line after it.
fn items(tab: &Tab) -> Vec<Item> {
    let mut out = Vec::new();
    for (n, l) in tab.lines.iter().enumerate() {
        let id = format!("m{n}");
        let sign = match (&l.why, tab.open == Some(n)) {
            (None, _) => "",
            (_, true) => "- ",
            _ => "+ ",
        };
        let text = format!("{sign}{}", l.text);
        out.push(Item::new(&id, text, i64::from(l.why.is_some())));
        if let Some(why) = l.why.as_ref().filter(|_| tab.open == Some(n)) {
            out.push(Item::new(id, why, 2));
        }
    }
    out
}

/// The cells of the tab in the table `bind`.
pub fn rows(bind: &str, tab: &Tab) -> Vec<(String, Cell)> {
    item_rows(bind, &items(tab))
}

/// The rows the tab takes in the table: as many as [`rows`] would build, counted without the cells
/// (CamCraftLabs#1512).
pub fn row_count(tab: &Tab) -> usize {
    rows::items_rows(&items(tab))
}
