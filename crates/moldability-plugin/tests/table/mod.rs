//! The panel's cells as the rows of a table, for the panel's tests.

use machinability_plugin::report::Cell;
use std::collections::BTreeMap;

/// The panel's rows of one table: row key to (id, text).
pub fn table(cells: &[(String, Cell)], bind: &str) -> BTreeMap<usize, (String, String)> {
    let mut out: BTreeMap<usize, (String, String)> = BTreeMap::new();
    for (path, c) in cells {
        let mut it = path.trim_start_matches('/').split('/');
        if it.next() != Some(bind) {
            continue;
        }
        let k: usize = it.next().expect("key").parse().expect("number");
        let Cell::Text(t) = c else { panic!("{path}") };
        match it.next() {
            Some("id") => out.entry(k).or_default().0 = t.clone(),
            Some("text") => out.entry(k).or_default().1 = t.clone(),
            other => panic!("{path}: {other:?}"),
        }
    }
    out
}
