//! The table of four columns (CamCraftLabs#1415): no text is cut, and every row of a line is the
//! same click.
//! Provenance: our own tests.

use plugin_panel::Cell;
use plugin_panel::overview::{BIND, CELL, KEYS, Line, rows};

fn cell<'a>(cells: &'a [(String, Cell)], row: usize, key: &str) -> &'a str {
    let path = format!("/{BIND}/{row}/{key}");
    match cells.iter().find(|(p, _)| *p == path) {
        Some((_, Cell::Text(t))) => t,
        other => panic!("{path}: {other:?}"),
    }
}

#[test]
fn a_long_text_goes_on_in_the_next_row_with_the_same_id() {
    let title = "Two walls that are too close to each other";
    let texts = |a: &str| {
        [
            a.into(),
            "8 places".into(),
            "Must fix".into(),
            "By hand".into(),
        ]
    };
    let lines = [
        Line {
            id: "r1|F1".into(),
            cells: texts(title),
        },
        Line {
            id: "r2|F2".into(),
            cells: texts("Short"),
        },
    ];
    let cells = rows(&lines);
    let count = cells.len() / 5;
    assert!(count > 2, "the long title takes more than one row");
    assert_eq!(cells.len(), count * 5, "each row has an id and four cells");
    let last = count - 1;
    let whole: Vec<&str> = (0..last).map(|k| cell(&cells, k, "problem")).collect();
    assert_eq!(whole.join(" "), title);
    for k in 0..last {
        assert_eq!(cell(&cells, k, "id"), "r1|F1");
    }
    assert_eq!(cell(&cells, 0, "where"), "8 places");
    assert_eq!(cell(&cells, 1, "where"), "", "a short text stands once");
    assert_eq!(cell(&cells, last, "id"), "r2|F2");
    for (k, key) in (0..count).flat_map(|k| KEYS.map(|key| (k, key))) {
        assert!(cell(&cells, k, key).chars().count() <= CELL);
    }
    assert!(rows(&[]).is_empty());
}
