//! The buttons that are grey until they can work, and the tab of lines that a click opens.
//! Provenance: our own tests.

use plugin_panel::lines::{self, Tab, TabLine};
use plugin_panel::{Cell, Widget as W, switch};

const TOP: [(&str, &str); 1] = [("settings", "Settings")];
const FIX: [(&str, &str); 2] = [("fix-row", "Fix this"), ("fix-like", "Fix all like this")];
const STEP: [(&str, &str); 1] = [("step-next", "Next")];
const LAYOUT: [W; 4] = [
    W::Group(&[1, 2, 3]),
    W::Toolbar(&TOP),
    W::Switched(&FIX),
    W::Switched(&STEP),
];

#[test]
fn only_the_buttons_that_can_be_grey_have_a_flag() {
    let all: Vec<&str> = switch::switched(&LAYOUT).collect();
    assert_eq!(all, ["fix-row", "fix-like", "step-next"]);
    assert_eq!(switch::path("fix-row"), "/on/fix-row");
    assert_eq!(
        switch::cells(all, false),
        [
            ("/on/fix-row".to_string(), Cell::Flag(false)),
            ("/on/fix-like".to_string(), Cell::Flag(false)),
            ("/on/step-next".to_string(), Cell::Flag(false)),
        ]
    );
}

fn tab() -> Tab {
    Tab {
        lines: vec![
            TabLine::heading("The steps"),
            TabLine::new(
                "1. Split the block",
                "The block is cut at the parting line.",
            ),
        ],
        open: None,
    }
}

fn texts(cells: &[(String, Cell)]) -> Vec<&str> {
    let text =
        |(path, cell): &'_ (String, Cell)| path.ends_with("/text") && matches!(cell, Cell::Text(_));
    let rows = cells.iter().filter(|c| text(c));
    rows.filter_map(|(_, cell)| match cell {
        Cell::Text(t) => Some(t.as_str()),
        _ => None,
    })
    .collect()
}

#[test]
fn a_click_opens_the_full_text_of_a_line_and_the_next_click_closes_it() {
    let shut = tab();
    assert_eq!(
        texts(&lines::rows("mold", &shut)),
        ["The steps", "+ 1. Split the block"]
    );
    assert_eq!(lines::line_of("m1"), Some(1));
    let open = lines::clicked(&shut, 1);
    let cells = lines::rows("mold", &open);
    assert_eq!(texts(&cells)[1], "- 1. Split the block");
    assert_eq!(texts(&cells).concat().matches("parting line").count(), 1);
    assert!(cells.contains(&("/mold/2/id".into(), Cell::Text("m1".into()))));
    assert_eq!(lines::clicked(&open, 1), shut);
    // A heading, and a line that is not there, change nothing.
    assert_eq!(lines::clicked(&open, 0), open);
    assert_eq!(lines::clicked(&open, 9), open);
    // A row of another table is not a line.
    for row in ["f3", "m", "mx", "", "info"] {
        assert_eq!(lines::line_of(row), None, "{row}");
    }
}

#[test]
fn a_kept_tab_reads_back() {
    let open = lines::clicked(&tab(), 1);
    let json = serde_json::to_string(&open).expect("json");
    assert_eq!(serde_json::from_str::<Tab>(&json).expect("tab"), open);
    let old: Tab = serde_json::from_str(r#"{"lines":[{"text":"a"}]}"#).expect("no open line");
    assert_eq!(
        old,
        Tab {
            lines: vec![TabLine::heading("a")],
            open: None
        }
    );
}
