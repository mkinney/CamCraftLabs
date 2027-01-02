//! A wall that the check cannot measure is said where a person and an agent look (CamCraftLabs#1618):
//! the answer on top, the tabs Fix and All, the saved report and the reply of `rate`. The part is a
//! block with a D6 hole 0.50 mm from a side that is written as a free surface.
//! Provenance: our own tests on our own parts.

#[path = "../../machinability-web/tests/holepart/mod.rs"]
#[allow(dead_code)]
mod holepart;
#[path = "../../machinability-web/tests/stepgen/mod.rs"]
#[allow(dead_code)]
mod stepgen;

use holepart::{Outside, part, plain};
use machinability::Settings;
use machinability_plugin::list::Saved;
use machinability_plugin::report::{Cell, reply, screen};
use machinability_plugin::{Rated, rate};

const START: &str = "Wall not measured: from D6.0 at ";
const NONE: &str = "No problems found.";

/// The hole `x` mm from the free side.
fn rated(x: f64) -> Rated {
    let outside = Outside::FreeSide {
        size: [60.0, 40.0, 10.0],
    };
    let text = part(outside, &[plain([x, 20.0], 6.0, 10.0)]);
    rate(&text, &Settings::default(), &["Body1".into()], &[]).expect("rate")
}

fn rows(r: &Rated, table: &str) -> Vec<String> {
    let cells = screen(&Saved::new(r.model.clone(), "Checked."));
    let start = format!("/{table}/");
    let text = |(at, c): &(String, Cell)| match c {
        Cell::Text(t) if at.starts_with(&start) && !at.ends_with("/id") => Some(t.clone()),
        _ => None,
    };
    cells.iter().filter_map(text).collect()
}

#[test]
fn the_panel_says_it_and_is_not_ready() {
    let r = rated(3.5);
    let top = rows(&r, "summary").join(" ");
    assert!(top.contains("Not ready: check incomplete"), "{top}");
    let fix = rows(&r, "step").join(" ");
    assert!(
        fix.contains(START) && fix.contains("about 0.50 mm"),
        "{fix}"
    );
    let all = rows(&r, "findings").join(" ");
    assert_eq!(all.matches(START).count(), 1, "{all}");
    if r.model.rules.is_empty() {
        // Right under the headline, not at the end of the list.
        assert!(all.contains(&format!("{NONE} {START}")), "{all}");
    }
    let page = machinability_plugin::page::html(&r);
    assert!(page.contains("Wall not measured"), "{page}");
}

#[test]
fn the_reply_to_an_agent_has_it() {
    let said = |x: f64| reply(&rated(x).analysis, &[], &[])["not_measured"].clone();
    let near = said(3.5);
    let one = near[0].as_str().expect("a sentence");
    assert!(
        one.starts_with(START) && one.contains("The check measures only"),
        "{one}"
    );
    assert_eq!(near.as_array().map(Vec::len), Some(1));
    // Far from the free side the list is there and empty.
    assert_eq!(said(30.0), serde_json::json!([]));
}
