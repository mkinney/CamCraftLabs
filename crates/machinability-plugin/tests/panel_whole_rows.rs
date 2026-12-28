//! No row of the panel's findings list is cut off (CamCraftLabs#309, item 1; review of
//! CamCraftLabs#423): a text longer than the panel's width goes on in the next row.

use machinability::Settings;
use machinability_plugin::list::{self, Saved, View};
use machinability_plugin::overview;
use machinability_plugin::panel;
use machinability_plugin::rate;
use machinability_plugin::report::Cell;

/// The (id, text, indent) rows of a list's cells, which come in threes.
fn rows(cells: &[(String, Cell)]) -> Vec<(String, String, i64)> {
    cells
        .chunks(3)
        .map(|c| match c {
            [
                (_, Cell::Text(id)),
                (_, Cell::Text(t)),
                (_, Cell::Integer(i)),
            ] => (id.clone(), t.clone(), *i),
            other => panic!("not a row: {other:?}"),
        })
        .collect()
}

/// The panel of `m` after a click on `row`.
fn click(m: &list::Model, row: &str) -> Saved {
    let mut saved = Saved::new(m.clone(), "");
    saved.view = list::clicked(m, &View::default(), row);
    saved.chosen = Some(row.into());
    saved
}

/// The rows with each text that goes on in the next row (the same id) put together again.
fn joined(rows: &[(String, String, i64)]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String, i64)> = Vec::new();
    for (id, text, indent) in rows {
        match out.last_mut() {
            // The place under a rule's line has the same id, one level deeper: another text.
            Some((last, t, i)) if last == id && i == indent => {
                t.push(' ');
                t.push_str(text);
            }
            _ => out.push((id.clone(), text.clone(), *indent)),
        }
    }
    out.into_iter().map(|(id, t, _)| (id, t)).collect()
}

/// The two parts of the issue's screenshots with the shared defaults (top only, 3 mm).
#[test]
fn every_rule_problem_and_place_is_shown_whole() {
    for part in ["slot_plate", "machinability_demo"] {
        let path = format!(
            "{}/../../data/machinability/solidcraft/{part}.step",
            env!("CARGO_MANIFEST_DIR")
        );
        let step = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let m = rate(&step, &Settings::default(), &["Body1".into()], &[])
            .expect("rate")
            .model;
        let mut more_rows = 0;
        for r in &m.rules {
            // The rule's own view opens all its problems, so every place is drawn.
            let all = rows(&overview::rows(&click(&m, &r.id)));
            for (_, t, i) in &all {
                assert!(t.chars().count() <= plugin_panel::room(*i), "{part}: {t}");
                assert!(!t.ends_with("..."), "{part}: {t}");
            }
            // Each row of a long text is a click on the same thing.
            let own = |(id, _, _): &&(String, String, i64)| {
                list::rule_of(&m, id) == Some(r.rule_id.as_str()) && *id != r.id
            };
            let drawn: Vec<_> = all.iter().filter(own).cloned().collect();
            let shown = joined(&drawn);
            more_rows += drawn.len() - shown.len();
            if r.points > 0.0 {
                let places = if r.count == 1 { "place" } else { "places" };
                let cost = format!("{} {places}, -{} points", r.count, panel::mm(r.points));
                assert_eq!(list::cost_text(r), Some(cost.clone()));
                let said = joined(&all);
                assert!(said.iter().any(|(_, t)| *t == cost), "{part}: {cost}");
            }
            let mut want = Vec::new();
            for p in &r.problems {
                want.push((p.id.clone(), list::problem_text(p)));
                want.extend(p.places.iter().map(|x| (x.id.clone(), x.text.clone())));
            }
            assert_eq!(shown, want, "{part}");
        }
        assert!(more_rows > 0, "{part}: a long text takes more than one row");
    }
}
