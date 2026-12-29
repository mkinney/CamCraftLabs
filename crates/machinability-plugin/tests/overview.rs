//! The tab All (CamCraftLabs#1415) on real parts: one line for each rule in the order of the
//! steps, the details of the chosen line, and nothing lost: **Show all** lists the places of every
//! rule, what the fixes do, and the score.
//! Provenance: our own tests on our own parts.

use machinability::Settings;
use machinability_plugin::list::{self, Saved, View};
use machinability_plugin::report::{Cell, screen};
use machinability_plugin::{Rated, fixarea, rate};
use plugin_panel::room;
use plugin_panel::width::of;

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
    let mut saved = Saved::new(m.clone(), "Rated.");
    let view = row.map(|r| list::clicked(m, &View::default(), r));
    saved.view = view.unwrap_or_default();
    saved.chosen = row.map(String::from);
    screen(&saved)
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
        for (k, (line, s)) in m.overview.iter().zip(steps).enumerate() {
            // The step's number stands before its title, so that "After step {k}" of another
            // line names this one (CamCraftLabs#1512).
            assert_eq!(
                (&line.id, &line.cells[0]),
                (&s.row, &format!("{}. {}", k + 1, s.title))
            );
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
        let cells = after(&m, None);
        assert!(!cells.iter().any(|(p, _)| p.starts_with("/overview/")));
        for t in texts(&cells, "/findings/", "/text") {
            assert!(of(&t) <= room(0), "{name}: {t}");
        }
    }
}

/// "or fix it now" stands only where a button can fix the step now (CamCraftLabs#1512).
#[test]
fn a_line_offers_the_fix_now_only_with_a_button() {
    let m = rated("machinability_demo").model;
    let steps = &m.steps.as_ref().expect("steps").list;
    let (mut with, mut without) = (0, 0);
    for (line, s) in m.overview.iter().zip(steps) {
        let fix = &line.cells[3];
        if fix.starts_with("After step") {
            let now = fix.ends_with(", or fix it now");
            assert_eq!(now, !s.ways.is_empty(), "{}: {fix}", s.rule_id);
            *(if now { &mut with } else { &mut without }) += 1;
        }
    }
    assert!(with > 0 && without > 0, "{with} with, {without} without");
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
        // The details open under the line, so nothing above the click moves; the other lines stay.
        let at = ids.iter().position(|id| *id == line.id).expect("the line");
        let rule = m.rules.iter().find(|r| r.id == line.id).expect("rule");
        let under = |id: &String| ids.iter().position(|x| x == id).expect("a row") > at;
        assert!(rule.problems.iter().all(|p| under(&p.id)));
        let others = m.rules.iter().filter(|r| r.id != line.id);
        for r in others {
            assert!(ids.contains(&r.id) && !ids.contains(&r.problems[0].id));
        }
        let mut saved = Saved::new(m.clone(), "");
        saved.chosen = Some(line.id.clone());
        // What the buttons do stands above the list (tests/say.rs).
        for fix in fixarea::items(&saved).into_iter().map(|i| i.text) {
            assert!(rows.join(" ").contains(&fix), "{fix}: {rows:?}");
        }
    }
}

#[test]
fn show_all_lists_every_rule_and_an_old_panel_still_opens() {
    let mut m = rated("slot_plate").model;
    let mut saved = Saved::new(m.clone(), "Rated.");
    saved.view.all = true;
    let ids = texts(&screen(&saved), "/findings/", "/id");
    for r in &m.rules {
        assert!(ids.contains(&r.id));
        assert!(r.problems.iter().all(|p| ids.contains(&p.id)));
    }
    // The file that a version before the table kept has no lines: the list makes them.
    m.overview.clear();
    let ids = texts(&after(&m, None), "/findings/", "/id");
    assert!(m.rules.iter().all(|r| ids.contains(&r.id)));
}

#[test]
fn a_part_with_nothing_to_fix_says_so() {
    let m = rated("clean").model;
    let cells = after(&m, None);
    assert!(m.rules.is_empty());
    let rows = texts(&cells, "/findings/", "/text");
    assert_eq!(rows[0], list::none_found());
    assert!(rows.iter().any(|t| t.starts_with("Score 100")), "{rows:?}");
}

/// The sentences of the list are no findings: a click on one leaves the row of the fix buttons alone.
#[test]
fn a_click_on_a_sentence_keeps_the_chosen_line() {
    let m = rated("machinability_demo").model;
    let line = &m.overview[0].id;
    let ids = texts(&after(&m, Some(line)), "/findings/", "/id");
    let event = |id: &String| serde_json::json!({"event": "press", "row": id});
    let sentences: Vec<_> = ids.iter().filter(|id| list::is_info_row(id)).collect();
    assert!(!sentences.is_empty());
    for id in sentences {
        let row = machinability_plugin::rated::row(&event(id), Some(line.clone()));
        assert_eq!(row.as_ref(), Some(line), "{id}");
    }
}
