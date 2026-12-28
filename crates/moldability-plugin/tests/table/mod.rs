//! The panel's cells as the rows of a table, for the panel's tests.

#![allow(dead_code)]

use machinability_plugin::report::Cell;
use moldability_plugin::kept::Kept;
use std::collections::BTreeMap;

/// The cells of the panel after **Show all**: the details list every line (CamCraftLabs#1415).
pub fn all_shown(panel: &Kept) -> Vec<(String, Cell)> {
    let mut panel = panel.clone();
    panel.all = true;
    panel.cells()
}

/// The first row of each finding or hint: it starts with the number that its id has. The other rows of a
/// long text share the id, and so does the line of its rule.
pub fn heads(rows: &BTreeMap<usize, (String, String)>) -> Vec<&String> {
    let number = |id: &str| id.split('|').next().map(|n| format!("{n}. "));
    let head = |(id, t): &&(String, String)| number(id).is_some_and(|n| t.starts_with(&n));
    rows.values().filter(head).map(|(_, t)| t).collect()
}

/// The panel's rows of one table: row key to (id, text).
pub fn table(cells: &[(String, Cell)], bind: &str) -> BTreeMap<usize, (String, String)> {
    let mut out: BTreeMap<usize, (String, String)> = BTreeMap::new();
    for (path, c) in cells {
        let mut it = path.trim_start_matches('/').split('/');
        if it.next() != Some(bind) {
            continue;
        }
        let k: usize = it.next().expect("key").parse().expect("number");
        let Cell::Text(t) = c else { continue };
        match it.next() {
            Some("id") => out.entry(k).or_default().0 = t.clone(),
            Some("text" | "label") => out.entry(k).or_default().1 = t.clone(),
            other => panic!("{path}: {other:?}"),
        }
    }
    out
}
