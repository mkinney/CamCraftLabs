//! The other sides in the panel (CamCraftLabs#1642) on our own part `clean`, which is right from the top:
//! laid on its side it gets the button that tries the other sides, the answer, the way there and the way
//! back. The clicks themselves run in SolidCraft (sequence-tests/other-sides.json).

use machinability::Settings;
use machinability::brep::Brep;
use machinability::geom::V;
use machinability::rotate::{advise, names};
use machinability::settings::{parse_directions, six_axes};
use machinability_plugin::intent::{self, Intent};
use machinability_plugin::list::{Model, Saved};
use machinability_plugin::on;
use machinability_plugin::options;
use machinability_plugin::other_sides::{self, ENTRY, Sides, picked};
use machinability_plugin::placed::Part;
use machinability_plugin::{Rated, overview, rate_part, rated};
use serde_json::{Value, json};

/// The part rotated a quarter about X: its top is at the front (+Z goes to -Y).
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
    let (s, used) = intent::settings(&values, None).expect("settings");
    let part = Part::still(on_its_side());
    let mut rated = rate_part(part, &s, &["Body1".into()], &[], None).expect("rate");
    intent::add(&mut rated, used, None);
    rated
}

/// Whether the button is on.
fn works(m: &Model) -> bool {
    on::entries(&Saved::new(m.clone(), "")).contains(&ENTRY)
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
    let ask = "The part cannot be made from the top. Press Try the other sides.";
    assert_eq!(first.1, ask);
    assert!(works(&top.model));

    let (a, s) = (&top.analysis, &top.settings);
    let hint = advise("part", &top.brep, a, s, &|_| true).expect("advise");
    let mut m = top.model.clone();
    m.sides = other_sides::answer(hint.as_ref(), None);
    assert!(!works(&m));
    let rows = head(&m, 3);
    let made = "Rotate the part: front side up. Then it can be made in one setup (";
    assert!(rows[0].1.starts_with(made), "{rows:?}");
    assert_eq!(rows[1].1, "Check it with this side up");
    assert!(rows[2].1.starts_with("Findings that go away"), "{rows:?}");
    // What goes away is that one line: neither the list nor the report has the findings too, and the
    // others keep their numbers.
    let hint = hint.expect("hint");
    assert!(!hint.gone.is_empty());
    let ids = |m: &Model| -> Vec<String> {
        let all = overview::items(&Saved::new(m.clone(), ""));
        all.into_iter().map(|i| i.id).collect()
    };
    let (before, after) = (ids(&top.model), ids(&m));
    let mut left_out = 0;
    for rule in &m.rules {
        let goes = rule.problems.iter().all(|p| m.sides.is_gone(p));
        left_out += usize::from(goes);
        assert!(before.contains(&rule.id));
        assert_eq!(after.contains(&rule.id), !goes, "{}", rule.title);
    }
    assert!(left_out > 0);
    let mut report = top.report.clone();
    top.model.sides.report(&mut report);
    assert_eq!(report.verdict, top.report.verdict);
    m.sides.report(&mut report);
    let verdict = format!("{} {}", m.sides.lines[0].text, top.report.verdict);
    assert_eq!(report.verdict, verdict);
    let left = top.report.items.len() - hint.gone.len();
    assert_eq!(report.items.len(), left);

    // The click on the second row checks the part from there, and the settings stay.
    let click = json!({"panel": "machinability", "event": "select", "row": rows[1].0});
    let there = check(&click);
    assert_eq!(there.analysis.setup_directions, ["front"]);
    assert!(there.analysis.outlook.is_none());
    let rows = head(&there.model, 2);
    assert_eq!(rows[0].1, "Checked with this side up: front.");
    assert_eq!(rows[1].1, "Check from the top again");

    let back = check(&json!({"panel": "machinability", "event": "select", "row": rows[1].0}));
    assert_eq!(back.analysis.setup_directions, ["top"]);
    assert_eq!(back.model.sides, top.model.sides);
}

/// The answer gives the score and the verdict too (CamCraftLabs#1644), in the reply, the panel and the report, and
/// the requirement is judged by them; it still counts each finding. The answer of an older panel has none.
#[test]
fn the_answer_gives_the_score_and_the_verdict() {
    let mut r = check(&json!({"panel": "machinability", "event": "press"}));
    let mut kept = r.model.clone();
    assert_eq!(r.analysis.score, 39.0);
    let hint = advise("part", &r.brep, &r.analysis, &r.settings, &|_| true).expect("advise");
    let sides = other_sides::answer(hint.as_ref(), r.model.sides.from.clone());
    sides.settle(&mut r).expect("settle");
    let want = "costly, but possible; 1 setup: front";
    assert_eq!(r.reply["verdict"], want);
    let score = r.reply["score"].as_f64().expect("score");
    assert!(score > 39.0 && score <= 69.0, "{score}");
    assert!(r.report.verdict.contains(want), "{}", r.report.verdict);
    machinability_plugin::requirement::add(&mut r, Some("score>=40 no \"cannot be made\""));
    let terms = &r.reply["requirement"]["checks"];
    assert_eq!(
        (&terms[0]["verdict"], &terms[1]["verdict"]),
        (&json!("passed"), &json!("failed"))
    );
    assert!(!other_sides::take(&mut kept, &r.model));
    assert_eq!(kept.rating, r.model.rating);
    assert!(kept.rating[0].contains(want), "{:?}", kept.rating);
    assert!(kept.steps.is_some_and(|s| s.failed));

    let mut old = json!(sides);
    old.as_object_mut().expect("an object").remove("outlook");
    let old: Sides = serde_json::from_value(old).expect("an older panel");
    let mut r = check(&json!({"panel": "machinability", "event": "press"}));
    old.settle(&mut r).expect("settle");
    assert_eq!(r.analysis.score, 39.0);
}

/// The settings are saved for all designs, so a check of another design can change them while the panel keeps
/// the answer for this one. Export report checks the part again with the new ones: from a block that is too
/// small it is impossible, whatever the other sides gave before. With the same settings the answer stands.
#[test]
fn an_answer_counts_only_for_the_settings_that_it_was_found_with() {
    let press = json!({"panel": "machinability", "event": "press"});
    let rated_from = |stock: Option<V>| {
        let values = json!({"tool_min_radius": 3.1});
        let (mut s, _) = intent::settings(&values, None).expect("settings");
        s.stock = stock;
        let part = Part::still(on_its_side());
        rate_part(part, &s, &["Body1".into()], &[], None).expect("rate")
    };
    let first = rated_from(None);
    let (a, s) = (&first.analysis, &first.settings);
    let hint = advise("part", &first.brep, a, s, &|_| true).expect("advise");
    let sides = other_sides::answer(hint.as_ref(), first.model.sides.from.clone());
    // As the panel keeps it in its file.
    let kept: Sides = serde_json::from_str(&json!(sides).to_string()).expect("read");

    let mut same = rated_from(None);
    kept.settle(&mut same).expect("settle");
    assert_eq!(
        same.analysis.verdict,
        "costly, but possible; 1 setup: front"
    );
    kept.stay(&mut same);
    assert_eq!(same.model.sides, sides);

    let mut small = rated_from(Some([1.0; 3]));
    let before = (small.reply.clone(), small.report.verdict.clone());
    kept.settle(&mut small).expect("settle");
    assert_eq!(small.analysis.verdict, "impossible on 3-axis as designed");
    assert!(small.analysis.score <= 39.0);
    assert_eq!((small.reply.clone(), small.report.verdict.clone()), before);
    let own = small.model.sides.clone();
    kept.stay(&mut small);
    let now = &small.model.sides;
    assert_eq!(*now, own);
    assert!(now.outlook.is_none() && now.gone.is_empty());

    // An answer that does not say its settings, as of an older panel, is not used.
    let old = Sides { from: None, ..kept };
    let mut r = check(&press);
    old.settle(&mut r).expect("settle");
    assert_eq!(r.analysis.score, 39.0);
}

/// A fix names a finding by its number in the check that the panel shows, so it checks from the same
/// sides, whatever the settings say.
#[test]
fn a_fix_looks_from_the_sides_that_the_panel_shows() {
    let click = json!({"panel": "machinability", "event": "select", "row": "side:-y"});
    let there = check(&click).model;
    let saved = json!({"directions": "6", "tool_min_radius": 3});
    let used = other_sides::shown(Some(saved.clone()), Some(&there));
    let from = |values: &Value, design: Option<&Intent>| {
        let (s, used) = intent::settings(values, design).expect("settings");
        (names(&s.directions), used)
    };
    assert_eq!(from(&used, None).0, "-y");
    // A fix puts its own fields on top, and keeps the side.
    let fix = options::merged(&used, &json!({"radius": 2, "tool_min_radius": 4}));
    assert_eq!(from(&fix, None).0, "-y");
    // The machine of the design's intent does not take the side back.
    let design = Intent::from_json(&json!({"machine": "6", "material": "steel-1018"}));
    let (sides, said) = from(&used, design.as_ref().ok());
    assert_eq!(sides, "-y");
    assert_eq!(
        (&said["machine"], &said["from"]["machine"]),
        (&json!("-y"), &json!("panel"))
    );
    assert_eq!(said["material"], "steel-1018");
    assert_eq!(other_sides::shown(Some(saved.clone()), None), saved);
    // A check from the settings chooses no side: a design intent that changed after it counts at once.
    let top = check(&json!({"panel": "machinability", "event": "press"})).model;
    assert_eq!(top.directions, None);
    assert_eq!(other_sides::shown(Some(saved.clone()), Some(&top)), saved);
    // Back to the top is a choice too, when the settings say six sides.
    let six = json!({"directions": "6", "side": "3axis"});
    let (sides, said) = from(&six, None);
    assert_eq!(
        (sides.as_str(), other_sides::chosen(&said)),
        ("+z", Some("3axis".into()))
    );
    // Export report does the same.
    let again = other_sides::again(&json!({"panel": "machinability"}), &there);
    assert_eq!(
        picked(again["row"].as_str().expect("row")),
        picked("side:-y")
    );
}

#[test]
fn the_rows_name_no_finding_and_only_a_stopped_part_from_the_top_has_them() {
    for row in ["side:-y", "side:3axis"] {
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
    let lines = |s: &Settings| -> Sides {
        let a = machinability::analyze("part", &part, s).expect("analyze");
        other_sides::sides(&a, s)
    };
    let six = Settings {
        directions: six_axes(),
        ..Settings::default()
    };
    assert_eq!(lines(&six), Sides::default());
    assert!(lines(&s("top")).ask);
    let there = lines(&s("-y,+y"));
    assert_eq!((there.lines.len(), there.ask), (2, false));
    assert_eq!(lines(&s("+x,+y")), Sides::default());
}

/// The button works again after a search that failed or ran out of time, and the reason stands there; the
/// list keeps every finding.
#[test]
fn a_search_that_failed_says_so_and_can_be_tried_again() {
    let failed = other_sides::answer(Some(&machinability::rotate::failed("no part")), None);
    assert!(failed.ask && failed.gone.is_empty());
    assert!(failed.lines[0].text.contains("no part"), "{failed:?}");
    let top = check(&json!({"panel": "machinability", "event": "press"}));
    let stopped = advise("part", &top.brep, &top.analysis, &top.settings, &|_| false);
    let stopped = other_sides::answer(stopped.expect("advise").as_ref(), None);
    assert!(stopped.ask, "{stopped:?}");
}
