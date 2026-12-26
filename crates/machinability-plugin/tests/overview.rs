//! The tab All (CamCraftLabs#1415) on real parts: one line for each rule in the order of the
//! steps, the details of the chosen line, and nothing lost: **Show all** lists the places of every
//! rule, what the fixes do, and the score.
//! Provenance: our own tests on our own parts.

use machinability::Settings;
use machinability_plugin::list::{self, Saved, View};
use machinability_plugin::report::{Cell, screen};
use machinability_plugin::{Rated, rate};
use plugin_panel::overview::CELL;

fn rated(name: &str) -> Rated {
    let path = format!(
        "{}/../../data/machinability/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let s = Settings {
        tool_min_radius: 1.0,
        directions: machinability::settings::six_axes(),
        ..Settings::default()
    };
    rate(&text, &s, &["Body1".into()], &[]).expect("rate")
}

/// The panel after a click on `row`, or before any click.
fn after(m: &list::Model, row: Option<&str>) -> Vec<(String, Cell)> {
    let view = row.map(|r| list::clicked(m, &View::default(), r));
    screen(&Saved {
        model: m.clone(),
        view: view.unwrap_or_default(),
        chosen: row.map(String::from),
        status: "Rated.".into(),
    })
}

fn texts(cells: &[(String, Cell)], bind: &str, key: &str) -> Vec<String> {
    let of = |(p, c): &(String, Cell)| match c {
        Cell::Text(t) if p.starts_with(bind) && p.ends_with(key) => Some(t.clone()),
        _ => None,
    };
    cells.iter().filter_map(of).collect()
}

#[test]
fn the_lines_are_the_steps_in_order_then_the_notes() {
    for name in ["slot_plate", "machinability_demo", "deep_hole"] {
        let m = rated(name).model;
        let steps = &m.steps.as_ref().expect("steps").list;
        assert_eq!(m.overview.len(), m.rules.len(), "{name}: one for each rule");
        for (line, s) in m.overview.iter().zip(steps) {
            assert_eq!((&line.id, &line.cells[0]), (&s.row, &s.title));
            let bad = if s.to_fix { "Must fix" } else { "Costly" };
            assert_eq!(line.cells[2], bad);
        }
        for line in &m.overview[steps.len()..] {
            assert_eq!(line.cells[2], "Note", "{name}: {line:?}");
        }
        for line in &m.overview {
            assert!(line.cells.iter().all(|t| !t.is_empty()), "{name}: {line:?}");
            assert!(
                m.rules.iter().any(|r| r.id == line.id),
                "{name}: a click on the line is a click on its rule"
            );
        }
        for key in ["/problem", "/where", "/bad", "/fix"] {
            for t in texts(&after(&m, None), "/overview/", key) {
                assert!(t.chars().count() <= CELL, "{name}{key}: {t}");
            }
        }
    }
}

#[test]
fn the_details_follow_the_chosen_line() {
    let m = rated("slot_plate").model;
    let score = |t: &Vec<String>| t.iter().any(|t| t.starts_with("Score "));
    let nothing = texts(&after(&m, None), "/findings/", "/text");
    assert!(score(&nothing), "{nothing:?}");
    for line in &m.overview {
        let cells = after(&m, Some(&line.id));
        let rows = texts(&cells, "/findings/", "/text");
        assert!(score(&rows), "{rows:?}");
        let ids = texts(&cells, "/findings/", "/id");
        assert_eq!(ids[0], line.id, "the rule comes first");
        let others = m.rules.iter().filter(|r| r.id != line.id);
        assert!(others.into_iter().all(|r| !ids.contains(&r.id)));
        let fix = list::chosen(&m, Some(&line.id)).join(" ");
        assert!(rows.join(" ").contains(&fix), "{fix}: {rows:?}");
    }
}

#[test]
fn show_all_lists_every_rule_and_an_old_panel_still_opens() {
    let mut m = rated("slot_plate").model;
    let saved = |m: &list::Model| Saved {
        model: m.clone(),
        view: View {
            all: true,
            ..View::default()
        },
        chosen: None,
        status: "Rated.".into(),
    };
    let ids = texts(&screen(&saved(&m)), "/findings/", "/id");
    for r in &m.rules {
        assert!(ids.contains(&r.id));
        assert!(r.problems.iter().all(|p| ids.contains(&p.id)));
    }
    // The file that a version before the table kept has no lines: the list makes them.
    m.overview.clear();
    let first = texts(&after(&m, None), "/overview/", "/id");
    assert_eq!(first[0], m.rules[0].id);
}

#[test]
fn a_part_with_nothing_to_fix_says_so() {
    let m = rated("clean").model;
    let cells = after(&m, None);
    let first = texts(&cells, "/overview/", "/problem");
    if m.rules.is_empty() {
        assert_eq!(first, ["Nothing to fix"]);
        let ids = texts(&cells, "/overview/", "/id");
        assert!(ids.iter().all(|id| list::is_info_row(id)));
    }
    let rows = texts(&cells, "/findings/", "/text");
    assert!(rows.iter().any(|t| t.starts_with("Score 100")), "{rows:?}");
}
