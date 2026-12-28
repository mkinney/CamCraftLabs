//! The tab All (CamCraftLabs#1415), for both plugins: one line for each kind of problem with what it
//! is, how bad, how to fix it and where, and under the chosen line its details. The panel of a
//! plugin's workspace is about 250 points wide, where four columns do not fit (CamCraftLabs#1498), so
//! the four stand under each other in one list, and the details open where the click was.
//! Provenance: our own layout against SolidCraft's panel widgets (Apache-2.0), v0.75.0.

use crate::rows::Item;
use serde::{Deserialize, Serialize};

/// The table of the list.
pub const BIND: &str = "findings";

/// One line: the row id that a click gives back, and what it says: the problem, where it is, how bad
/// it is and how it is fixed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub id: String,
    pub cells: [String; 4],
}

/// The items of `line`: the problem, and under it how bad, how to fix it and where.
pub fn items(line: &Line) -> Vec<Item> {
    let [problem, place, bad, fix] = &line.cells;
    let mut facts = String::new();
    for fact in [bad, fix, place].into_iter().filter(|x| !x.is_empty()) {
        if !facts.is_empty() {
            facts.push_str(" · ");
        }
        facts.push_str(fact);
    }
    let mut out = vec![Item::new(&line.id, problem, 0)];
    if !facts.is_empty() {
        out.push(Item::new(&line.id, facts, 1));
    }
    out
}
