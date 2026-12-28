//! The listener writes the two say lists over the panel (CamCraftLabs#1498, review of #1499): the
//! rating's own lines when the design is the rated one, and "Press Check part first" when it is
//! not, so that a grey button never keeps the text of the undone rating, and the lists of a panel
//! after a restart are not empty.
//! Provenance: our own tests.

use machinability_plugin::listen;
use machinability_plugin::on::Design;
use machinability_plugin::rated;
use machinability_plugin::report::Cell;
use machinability_plugin::text::t;
use plugin_panel::{WIDTH, wrap};
use serde_json::json;

fn say() -> [Vec<String>; 2] {
    [
        vec!["Fix this: rounds 8 corners with R1.3.".to_string()],
        vec![
            "Fix all corners: rounds 8 corners.".to_string(),
            "Fix chosen: rounds one corner.".to_string(),
        ],
    ]
}

/// The rows of the list `bind` as texts.
fn rows(cells: &[(String, Cell)], bind: &str) -> Vec<String> {
    let start = format!("/{bind}/");
    cells
        .iter()
        .filter_map(|(p, c)| match c {
            Cell::Text(t) if p.starts_with(&start) && !p.ends_with("/id") => Some(t.as_str()),
            _ => None,
        })
        .map(String::from)
        .collect()
}

#[test]
fn a_changed_design_says_to_check_again() {
    let cells = listen::say_cells(Design::Changed, Some(&say()));
    for bind in ["say-fix", "say-all"] {
        let rows = rows(&cells, bind);
        assert_eq!(rows[0], t("step.press"), "{bind}: {rows:?}");
        assert!(!rows.join(" ").contains("rounds 8"), "{bind}: {rows:?}");
    }
}

#[test]
fn another_design_says_to_check_again() {
    let cells = listen::say_cells(Design::Other, None);
    for bind in ["say-fix", "say-all"] {
        assert_eq!(
            rows(&cells, bind),
            vec![t("step.press").to_string()],
            "{bind}"
        );
    }
}

#[test]
fn the_rated_design_gets_its_own_lines() {
    let cells = listen::say_cells(Design::Rated, Some(&say()));
    let s = say();
    for (bind, texts) in [("say-fix", &s[0]), ("say-all", &s[1])] {
        let want: Vec<String> = texts.iter().flat_map(|x| wrap(x, WIDTH)).collect();
        assert_eq!(rows(&cells, bind), want, "{bind}");
    }
}

#[test]
fn an_older_rating_leaves_the_lists() {
    assert!(listen::say_cells(Design::Rated, None).is_empty());
    let cells = listen::say_cells(Design::Changed, None);
    assert_eq!(rows(&cells, "say-fix"), vec![t("step.press").to_string()]);
    assert_eq!(rows(&cells, "say-all"), vec![t("step.press").to_string()]);
}

#[test]
fn the_record_keeps_the_lines() {
    let s = say();
    let record = rated::with_say(
        rated::record(&json!({"id": "d1"}), None, "Ready to make"),
        s.clone(),
    );
    let ratings = json!({"designs": {"d1": record}, "order": ["d1"]});
    let state = listen::record(Some(&ratings), Some("d1"));
    let kept = state
        .current
        .expect("the rating of the shown design")
        .say
        .expect("the lines above the lists");
    assert_eq!(kept, s);
}

/// The listener of the panel calls what it writes, and every rating stores its lines
/// (CamCraftLabs#1498): the glue is only the WebAssembly build, so the source is held here.
#[test]
fn the_panel_calls_what_the_listener_writes() {
    let changed = include_str!("../src/component/changed.rs");
    assert!(
        changed.contains("crate::listen::say_cells(design, say)"),
        "{changed}"
    );
    let component = include_str!("../src/component.rs");
    assert!(
        component.contains("crate::rated::with_say(record, say)"),
        "{component}"
    );
}
