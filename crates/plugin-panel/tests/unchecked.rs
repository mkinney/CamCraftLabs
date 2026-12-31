//! The panel of a design without a current check shows the page that says so and nothing else (CamCraftLabs#1597).
//! Provenance: our own tests.

use plugin_panel::unchecked::{note, only, only_within, rows, tails, under};
use plugin_panel::{Cell, Widget as W, label_rows, list_rows, switch, table};

const FIX: [(&str, &str); 2] = [("fix-all", "Fix all"), ("step-next", "Next")];
const MAKE: [(&str, &str); 1] = [("make-it", "Make it")];
const LAYOUT: [W; 7] = [
    W::Group(&[1, 2, 3, 4, 5, 6]),
    W::List { bind: "/status" },
    W::Switched(&FIX),
    table("/findings", "List"),
    W::List { bind: "/status" },
    W::Switched(&MAKE),
    table("/log", "Log"),
];

type Cells = Vec<(String, Cell)>;

/// A panel with `n` rows in the list, `status` in the status and two rows in the log.
fn drawn(n: usize, status: usize) -> Cells {
    let list = |n: usize| vec![("f1|".to_string(), "a finding".to_string()); n];
    let mut out = list_rows("findings", &list(n));
    out.extend(label_rows("status", vec!["said"; status]));
    out.extend(list_rows("log", &list(2)));
    out.extend(switch::cells(["fix-all", "step-next"], true));
    out
}

fn page() -> Cells {
    let mut out = label_rows("status", ["not checked"]);
    out.extend(list_rows("findings", &[("none|".into(), "check".into())]));
    out.extend(switch::cells(["make-it"], true));
    out
}

fn get<'a>(cells: &'a Cells, path: &str) -> Option<&'a Cell> {
    cells.iter().rev().find(|(p, _)| p == path).map(|(_, c)| c)
}

#[test]
fn the_rows_are_those_of_each_design() {
    let a = note(None, "a", &LAYOUT, &drawn(12, 3), false);
    let both = note(Some(&a), "b", &LAYOUT, &drawn(1, 1), false);
    let of = |id: &str| rows(Some(&both), id, &LAYOUT);
    let want = |status, findings| {
        [
            ("status", "label", status),
            ("findings", "text", findings),
            ("log", "text", 2),
        ]
    };
    assert_eq!(of("a"), want(3, 12));
    assert_eq!(of("b"), want(1, 1));
    assert!(of("c").iter().all(|(.., n)| *n == 0));
    // Drawn over, the longer rows can still stand; drawn on a cleared panel they cannot.
    let over = note(Some(&both), "a", &LAYOUT, &drawn(2, 5), true);
    assert_eq!(rows(Some(&over), "a", &LAYOUT)[..2], want(5, 12)[..2]);
    let clear = note(Some(&both), "a", &LAYOUT, &drawn(2, 5), false);
    assert_eq!(rows(Some(&clear), "a", &LAYOUT)[..2], want(5, 2)[..2]);
    // A JSON text, as the user storage takes it, and a broken one is of no design.
    assert!(serde_json::from_str::<String>(&both).is_ok());
    for broken in [None, Some(""), Some("\"x 1 2\""), Some("{}")] {
        assert!(rows(broken, "a", &LAYOUT).iter().all(|(.., n)| *n == 0));
    }
}

#[test]
fn the_design_that_was_drawn_longest_ago_goes_first() {
    let mut kept = None;
    for k in 0..40 {
        kept = Some(note(
            kept.as_deref(),
            &k.to_string(),
            &LAYOUT,
            &drawn(4, 1),
            false,
        ));
        kept = Some(note(kept.as_deref(), "used", &LAYOUT, &drawn(4, 1), false));
    }
    let has = |id: &str| rows(kept.as_deref(), id, &LAYOUT)[1].2 == 4;
    assert!(has("used") && has("39") && has("9"));
    assert!(!has("0") && !has("8"));
}

/// A run with little fuel (CamCraftLabs#1600): every button first, then the short tables, and the longest one as
/// far as the cells go.
#[test]
fn a_long_list_does_not_keep_the_buttons_on() {
    let kept = note(None, "a", &LAYOUT, &drawn(2000, 9), false);
    let own = || rows(Some(&kept), "a", &LAYOUT);
    let mut cells = page();
    only_within(&mut cells, &LAYOUT, own(), 60);
    assert_eq!(cells.len(), 60);
    for entry in ["fix-all", "step-next"] {
        assert_eq!(get(&cells, &switch::path(entry)), Some(&Cell::Flag(false)));
    }
    let empty = Some(&Cell::Text(String::new()));
    assert_eq!(get(&cells, "/status/8/label"), empty);
    assert_eq!(get(&cells, "/findings/20/text"), empty);
    assert_eq!(get(&cells, "/findings/100/text"), None);
    // A page that has so many cells itself keeps them all, and its buttons go off.
    let mut cells = page();
    only_within(&mut cells, &LAYOUT, own(), 1);
    assert_eq!(cells.len(), page().len() + 2);
    // With room for all of them it is the plain rule.
    let (mut one, mut two) = (page(), page());
    only_within(&mut one, &LAYOUT, own(), 5000);
    only(&mut two, &LAYOUT, own());
    assert_eq!(one, two);
    assert_eq!(get(&one, "/findings/1999/text"), empty);
}

#[test]
fn only_the_page_is_left() {
    let kept = note(None, "a", &LAYOUT, &drawn(4, 3), false);
    let mut cells = page();
    only(&mut cells, &LAYOUT, rows(Some(&kept), "a", &LAYOUT));
    let empty = Cell::Text(String::new());
    for path in [
        "/findings/1/text",
        "/findings/3/text",
        "/status/1/label",
        "/status/2/label",
    ] {
        assert_eq!(get(&cells, path), Some(&empty), "{path}");
    }
    assert_eq!(
        get(&cells, "/findings/0/text"),
        Some(&Cell::Text("check".into()))
    );
    assert_eq!(get(&cells, "/findings/4/text"), None);
    // Each button is off, but for the one that the page turns on.
    for (entry, on) in [("fix-all", false), ("step-next", false), ("make-it", true)] {
        assert_eq!(
            get(&cells, &switch::path(entry)),
            Some(&Cell::Flag(on)),
            "{entry}"
        );
    }
    // The run log is not of a check, and a listener that draws one table leaves the buttons.
    assert!(!cells.iter().any(|(p, _)| p.starts_with("/log/")));
    let mut one = label_rows("status", ["x"]);
    under(&mut one, rows(Some(&kept), "a", &LAYOUT));
    assert_eq!(one.len(), 3);
    // The rows of one table from a row on, as far as the cells go.
    for (most, cells) in [(usize::MAX, 3), (2, 2)] {
        let mut left = vec![];
        tails(
            &mut left,
            &[("findings", 1)],
            &rows(Some(&kept), "a", &LAYOUT),
            most,
        );
        assert_eq!(left.len(), cells);
        assert_eq!(left[0].0, "/findings/1/text");
    }
    for (from, to) in [(0, 1234), (7, 12), (99, 101), (995, 1003)] {
        let mut left = vec![];
        let long = vec![("findings", "text", to)];
        tails(&mut left, &[("findings", from)], &long, usize::MAX);
        let want = (from..to).map(|k| format!("/findings/{k}/text"));
        assert!(left.into_iter().map(|(p, _)| p).eq(want), "{from} to {to}");
    }
}
