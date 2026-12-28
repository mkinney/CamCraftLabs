//! The list of the tab All (CamCraftLabs#1415, #1498): the problem first, and under it how bad it is,
//! how it is fixed and where.
//! Provenance: our own tests.

use plugin_panel::overview::{Line, items};

fn line(cells: [&str; 4]) -> Line {
    Line {
        id: "r1|F1".into(),
        cells: cells.map(String::from),
    }
}

#[test]
fn a_line_says_the_problem_and_then_how_bad_how_to_fix_it_and_where() {
    let got = items(&line(["Thin wall", "8 places", "Must fix", "By hand"]));
    let got: Vec<_> = got
        .iter()
        .map(|i| (i.id.as_str(), i.text.as_str(), i.indent))
        .collect();
    assert_eq!(
        got,
        [
            ("r1|F1", "Thin wall", 0),
            ("r1|F1", "Must fix · By hand · 8 places", 1)
        ]
    );
}

#[test]
fn an_empty_fact_leaves_no_sign() {
    let got = items(&line(["Thin wall", "", "Must fix", ""]));
    assert_eq!(got[1].text, "Must fix");
    assert_eq!(items(&line(["Thin wall", "", "", ""])).len(), 1);
}
