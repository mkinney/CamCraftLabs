//! No row of the panel's findings list is cut off (CamCraftLabs#309, item 1; review of
//! CamCraftLabs#423): a text longer than the panel's width goes on in the next row.

use machinability::Settings;
use machinability_plugin::list::{self, View};
use machinability_plugin::panel::{self, WIDTH};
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

/// The rows with each text that goes on in the next row (the same id) put together again.
fn joined(rows: &[(String, String, i64)]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String, i64)> = Vec::new();
    for (id, text, indent) in rows {
        match out.last_mut() {
            Some((last, t, i)) if last == id => {
                assert_eq!(i, indent, "{id}: a text keeps its indent");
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
            let view = list::clicked(&m, &View::default(), &r.id);
            let drawn = rows(&list::rows(&m, &view));
            for (id, t, _) in &drawn {
                assert!(t.chars().count() <= WIDTH, "{part}: {t}");
                assert!(!t.ends_with("..."), "{part}: {t}");
                // Each row of a long text is a click on the same thing.
                assert_eq!(list::rule_of(&m, id), Some(r.rule_id.as_str()));
            }
            let shown = joined(&drawn);
            more_rows += drawn.len() - shown.len();
            let mut points = String::new();
            if r.points > 0.0 {
                points = format!(", -{} points", panel::mm(r.points));
            }
            let places = if r.count == 1 { "place" } else { "places" };
            let rule = format!("{}: {} {places}{points}", r.title, r.count);
            assert_eq!(shown[0], (r.id.clone(), rule), "{part}");
            let mut want = vec![shown[0].clone()];
            for p in &r.problems {
                want.push((p.id.clone(), list::problem_text(p)));
                want.extend(p.places.iter().map(|x| (x.id.clone(), x.text.clone())));
            }
            assert_eq!(shown, want, "{part}");
        }
        assert!(more_rows > 0, "{part}: a long text takes more than one row");
    }
}
