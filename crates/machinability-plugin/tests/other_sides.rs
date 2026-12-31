//! The other sides in the panel (CamCraftLabs#1642) on our own part `clean`, which is right from the top:
//! laid on its side it gets the row that tries the other sides, the answer, the way there and the way
//! back. The clicks themselves run in SolidCraft (sequence-tests/other-sides.json).

use machinability::Settings;
use machinability::brep::Brep;
use machinability::geom::V;
use machinability::rotate::advise;
use machinability::settings::{parse_directions, six_axes};
use machinability_plugin::list::{Model, Saved};
use machinability_plugin::other_sides::{self, Click, Line, picked};
use machinability_plugin::placed::Part;
use machinability_plugin::{Rated, overview, rate_part, rated};
use serde_json::{Value, json};

/// The part turned a quarter about X: its top is at the front (+Z goes to -Y).
fn on_its_side() -> Brep {
    let p = format!(
        "{}/../../data/machinability/solidcraft/clean.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(p).expect("file");
    let mut b = machinability_web::step::read(&text).expect("read");
    let quarter = |[x, y, z]: V| [x, -z, y];
    for f in &mut b.faces {
        f.vertices.iter_mut().for_each(|v| *v = quarter(*v));
        f.normal = quarter(f.normal);
        (f.axis, f.origin) = (f.axis.map(quarter), f.origin.map(quarter));
    }
    for e in &mut b.edges {
        for p in [&mut e.a, &mut e.b, &mut e.mid] {
            *p = quarter(*p);
        }
        e.normals = e.normals.map(|n| n.map(quarter));
    }
    b
}

fn check(params: &Value) -> Rated {
    let values = other_sides::settings(params, Some(json!({"tool_min_radius": 3})));
    let s = machinability_plugin::options::settings(&values).expect("settings");
    rate_part(Part::still(on_its_side()), &s, &["Body1".into()], &[], None).expect("rate")
}

/// The first rows of the tab All: id and text.
fn head(m: &Model, n: usize) -> Vec<(String, String)> {
    let all = overview::items(&Saved::new(m.clone(), ""));
    all.into_iter().take(n).map(|i| (i.id, i.text)).collect()
}

#[test]
fn a_part_on_its_side_is_asked_answered_checked_and_brought_back() {
    let press = json!({"panel": "machinability", "event": "press"});
    let top = check(&press);
    let first = head(&top.model, 1).remove(0);
    assert_eq!(first.1, "Click here to try the other sides.");
    assert_eq!(picked(&first.0), Some(Click::Ask));

    let (a, s) = (&top.analysis, &top.settings);
    let hint = advise("part", &top.brep, a, s).expect("advise");
    let mut m = top.model.clone();
    m.sides = other_sides::answer(hint.as_ref());
    let rows = head(&m, 3);
    let made = "Rotate the part: front side up. Then it can be made in one setup (";
    assert!(rows[0].1.starts_with(made), "{rows:?}");
    assert_eq!(rows[1].1, "Check it with this side up");
    assert!(rows[2].1.starts_with("Findings that go away"), "{rows:?}");
    // The answer stands in the report, before the verdict.
    let said = other_sides::verdict(&m.sides, "Score 39.");
    assert_eq!(said, format!("{} Score 39.", m.sides[0].text));

    // The click on the second row checks the part from there, and the settings stay.
    let click = json!({"panel": "machinability", "event": "select", "row": rows[1].0});
    let there = check(&click);
    assert_eq!(there.analysis.setup_directions, ["front"]);
    assert!(!there.analysis.verdict.contains("impossible"));
    let rows = head(&there.model, 2);
    assert_eq!(rows[0].1, "Checked with this side up: front.");
    assert_eq!(rows[1].1, "Check from the top again");

    let back = check(&json!({"panel": "machinability", "event": "select", "row": rows[1].0}));
    assert_eq!(back.analysis.setup_directions, ["top"]);
    assert_eq!(back.model.sides, top.model.sides);
}

/// A fix names a finding by its number in the check that the panel shows, so it checks from the same
/// sides, whatever the settings say.
#[test]
fn a_fix_looks_from_the_sides_that_the_panel_shows() {
    let click = json!({"panel": "machinability", "event": "select", "row": "side:-y"});
    let there = check(&click).model;
    let saved = json!({"directions": "6", "tool_min_radius": 3});
    let used = other_sides::shown(Some(saved.clone()), Some(&there));
    assert_eq!(used, json!({"directions": "-y", "tool_min_radius": 3}));
    assert_eq!(other_sides::shown(Some(saved.clone()), None), saved);
    // Export report does the same.
    let again = other_sides::again(&json!({"panel": "machinability"}), &there);
    assert_eq!(
        picked(again["row"].as_str().expect("row")),
        picked("side:-y")
    );
}

#[test]
fn the_rows_name_no_finding_and_only_a_stopped_part_from_the_top_has_them() {
    for row in ["side?", "side:-y", "side:3axis"] {
        assert_eq!(
            rated::row(&json!({"row": row}), Some("1|0.1".into())).as_deref(),
            Some("1|0.1")
        );
    }
    assert_eq!(picked("1|0.1"), None);
    let s = |d: &str| Settings {
        directions: parse_directions(d).expect("directions"),
        ..Settings::default()
    };
    let part = on_its_side();
    let lines = |s: &Settings| -> Vec<Line> {
        let a = machinability::analyze("part", &part, s).expect("analyze");
        other_sides::lines(&a, s)
    };
    let six = Settings {
        directions: six_axes(),
        ..Settings::default()
    };
    assert!(lines(&six).is_empty());
    assert_eq!(lines(&s("top")).len(), 1);
    assert_eq!(lines(&s("-y,+y")).len(), 2);
    assert!(lines(&s("+x,+y")).is_empty());
    // Tilted directions come from the saved settings alone.
    assert_eq!(other_sides::directions(&s("3+2")), None);
    assert_eq!(other_sides::directions(&s("top")).as_deref(), Some("+z"));
}
