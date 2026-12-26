//! The table under the overview in the tab All (CamCraftLabs#1415): the places of the chosen rule
//! (list.rs), what the fixes do there (fixarea.rs), then the score and the rest of the rating
//! (panel.rs). They were three tables; SolidCraft gives a table with another one under it only a
//! few rows, so they are one. **Show all** lists the places of every rule.
//! Provenance: our own layout.

use crate::clean::INFO_ROW;
use crate::list;
use crate::panel::{WIDTH, score_rows, wrap};
use crate::report::Cell;
use plugin_panel::cell_row;

/// The first number of the rows of a sentence here: the clean rows of the list count from 0.
const FIRST_INFO: usize = 1000;

/// The cells of the details of the panel `saved`.
pub fn rows(saved: &list::Saved) -> Vec<(String, Cell)> {
    let (m, view) = (&saved.model, &saved.view);
    let mut out = if m.rules.is_empty() || view.all || view.only.is_some() {
        list::rows(m, view)
    } else {
        Vec::new()
    };
    let fix = list::chosen(m, saved.chosen.as_deref());
    let fix = fix.iter().flat_map(|text| wrap(text, WIDTH));
    for (i, text) in fix.chain(score_rows(&m.rating)).enumerate() {
        let k = out.len() / 3;
        let id = format!("{INFO_ROW}{}", FIRST_INFO + i);
        out.extend(cell_row("findings", k, &id, &text));
        out.push((format!("/findings/{k}/indent"), Cell::Integer(0)));
    }
    out
}
