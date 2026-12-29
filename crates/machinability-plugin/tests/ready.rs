//! "Ready to make" stands on top only when the whole check ran on the design as it is now and the
//! design's requirement, if it has one, passed (CamCraftLabs#1386): a test for each state in which
//! it must not. The rows are what the panel draws; SolidCraft shows about the first three.
//! Provenance: our own tests on our own parts.

use machinability::Settings;
use machinability_plugin::list::Saved;
use machinability_plugin::listen::{self, Listen, Shown};
use machinability_plugin::panel::WIDTH;
use machinability_plugin::report::{Cell, screen};
use machinability_plugin::steps::{self, NEXT};
use machinability_plugin::text::CATALOGS;
use machinability_plugin::{Rated, rate, rated, requirement};
use serde_json::{Value, json};

const READY: &str = "Ready to make";
const FAILED: &str = "Your requirement failed";
const OPEN: &str = "Not ready: check incomplete";
const UNCHECKED: &str = "Not checked yet";

fn rate_part(name: &str, s: &Settings, bodies: usize, faces: &[Value]) -> Rated {
    let path = format!(
        "{}/../../data/machinability/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let bodies: Vec<String> = (1..=bodies).map(|n| format!("Body{n}")).collect();
    rate(&text, s, &bodies, faces).unwrap()
}

fn clean(s: &Settings) -> Rated {
    rate_part("clean", s, 1, &[])
}

fn saved(r: &Rated) -> Saved {
    Saved::new(r.model.clone(), "Only the shape was checked.")
}

fn rows(s: &Saved, table: &str) -> Vec<String> {
    let cells = screen(s);
    let key = if table == "summary" { "label" } else { "text" };
    let text = |k: usize| {
        let path = format!("/{table}/{k}/{key}");
        cells.iter().rev().find_map(|(p, c)| match c {
            Cell::Text(t) if *p == path => Some(t.clone()),
            _ => None,
        })
    };
    (0..).map_while(text).collect()
}

/// The part is not ready: the top says `answer`, the tab All and the tab Fix say
/// `why`, and nothing sends the user on to make it.
fn not_ready(r: &Rated, answer: &str, why: &str) {
    let s = saved(r);
    let top = rows(&s, "summary");
    assert_eq!(top[0], answer);
    assert!(!top.iter().any(|t| t == READY || t == "Nothing to fix"));
    let all = rows(&s, "findings").join(" ");
    assert!(all.contains(why), "{all}");
    let fix = rows(&s, "step").join(" ");
    assert!(fix.contains(why), "{fix}");
    assert!(!fix.contains("Make it") && !fix.contains("no problem"));
}

#[test]
fn a_requirement_that_failed_is_the_answer() {
    for line in ["setups<=0", "score>=101", "setups<=0 no MACH-TRAVEL"] {
        let mut r = clean(&Settings::default());
        requirement::add(&mut r, Some(line));
        not_ready(&r, FAILED, "Requirement failed: ");
        assert_eq!(rows(&saved(&r), "summary")[1], "The tab Fix says why.");
        // A button of the tab Fix does not say "Nothing to fix" either.
        let mut todo = r.model.steps.unwrap();
        assert_eq!(todo.press(NEXT), Err("The tab Fix says why."));
    }
    let mut r = clean(&Settings::default());
    requirement::add(&mut r, Some("setups<=2"));
    assert_eq!(rows(&saved(&r), "summary")[0], READY);
}

#[test]
fn a_requirement_that_was_not_judged_is_not_ready() {
    // Its rule did not run, or a stored line does not read.
    for line in ["no MACH-TRAVEL", "faces<3"] {
        let mut r = clean(&Settings::default());
        requirement::add(&mut r, Some(line));
        not_ready(&r, OPEN, "Requirement needs review: ");
    }
    // After a fix, SolidCraft did not give the design's data.
    let mut r = clean(&Settings::default());
    requirement::add_read(&mut r, Err::<Option<String>, _>("refused"));
    not_ready(&r, OPEN, "Your requirement is not checked yet");
    let mut r = clean(&Settings::default());
    requirement::add_read(&mut r, Ok::<_, ()>(Some("setups<=0".into())));
    not_ready(&r, FAILED, "Requirement failed: ");
    let mut r = clean(&Settings::default());
    requirement::add_read(&mut r, Ok::<_, ()>(None));
    assert_eq!(rows(&saved(&r), "summary")[0], READY);
}

/// "Can be made, but costly" is a yes too; "Can't be made yet" stays, with its counts.
#[test]
fn a_failed_requirement_also_takes_the_place_of_costly() {
    let mut r = rate_part("../parts/edge_chamfer", &Settings::default(), 1, &[]);
    let costly = rows(&saved(&r), "summary");
    assert_eq!(costly[0], "Can be made, but costly");
    requirement::add(&mut r, Some("setups<=0"));
    not_ready(&r, FAILED, "Requirement failed: ");
    assert_eq!(rows(&saved(&r), "summary")[1], costly[1]);
    let mut r = rate_part("machinability_demo", &Settings::default(), 1, &[]);
    requirement::add(&mut r, Some("setups<=0"));
    not_ready(&r, "Can't be made yet", "Requirement failed: ");
}

#[test]
fn a_check_that_did_not_run_is_not_ready() {
    // Hardened, but the check is for steel only.
    let hard = |material: &str| Settings {
        hardened: true,
        material: material.into(),
        ..Settings::default()
    };
    not_ready(&clean(&hard("aluminum-6061")), OPEN, "Hardening is not");
    let steel = rows(&saved(&clean(&hard("steel-1018"))), "step").join(" ");
    assert!(!steel.contains("Hardening is not"), "{steel}");
    // A picked machine, and a material with no cutting speed in the table.
    let mill = |material: &str| Settings {
        machine: Some("tormach-770mx".into()),
        material: material.into(),
        ..Settings::default()
    };
    let titanium = clean(&mill("titanium-6al4v"));
    not_ready(&titanium, OPEN, "The spindle speed is not");
    let known = rows(&saved(&clean(&mill("aluminum-6061"))), "step").join(" ");
    assert!(!known.contains("spindle"), "{known}");
}

#[test]
fn a_thread_that_no_hole_was_checked_for_is_not_ready() {
    // Confirmed in the design, but the part has no such hole.
    let s = Settings {
        tapped: vec!["M5 x 0.8".into()],
        ..Settings::default()
    };
    not_ready(&clean(&s), OPEN, "the thread M5 x 0.8, so");
    // In the name of a face that is not a hole's.
    let face = json!({"faces": [{"index": 0, "name": "M6x1", "surface_type": "plane", "area": 1.0, "centroid": [900.0, 0.0, 0.0]}]});
    let r = rate_part("clean", &Settings::default(), 1, &[face]);
    not_ready(&r, OPEN, "the thread M6x1, so");
}

#[test]
fn face_names_that_were_not_read_are_not_ready() {
    let none = json!({"faces": []});
    let s = Settings::default();
    let r = rate_part("clean", &s, 1, &[Value::Null]);
    not_ready(&r, OPEN, "Some face names were not read");
    // More bodies than were asked.
    let r = rate_part("clean", &s, 2, std::slice::from_ref(&none));
    not_ready(&r, OPEN, "Some face names were not read");
    let r = rate_part("clean", &s, 1, &[none]);
    assert_eq!(rows(&saved(&r), "summary")[0], READY);
}

/// A click on the kept panel of a design that changed draws no old answer, and the kept panel has
/// it still, for an undo.
#[test]
fn a_kept_panel_of_a_changed_design_has_no_answer() {
    let mut s = saved(&clean(&Settings::default()));
    let kept = serde_json::to_string(&s).unwrap();
    s.model.steps.as_mut().unwrap().old = true;
    let top = rows(&s, "summary");
    assert_eq!(
        (top[0].as_str(), top[1].as_str()),
        (UNCHECKED, "Press Check part first")
    );
    let step = rows(&s, "step").join(" ");
    assert_eq!(step, "Press Check part to see the steps.");
    assert_eq!(serde_json::to_string(&s).unwrap(), kept, "never kept");
}

fn token(design: &str, n: u32) -> Value {
    json!({"document_id": design, "revision": format!("r:{n}")})
}

/// The listener's record of the clean part, rated as design `d` with the data `asked`.
fn listener(asked: &Value) -> Listen {
    let r = clean(&Settings::default());
    let record = rated::record(&token("d", 1), Some("shape".into()), "Rated.");
    let record = rated::with_top(record, steps::top(&r.model), data(asked));
    let all = rated::with_rating(None, &token("d", 1), record);
    let text = serde_json::to_string(&listen::record(Some(&all), Some("d"))).unwrap();
    listen::read(Some(&text)).unwrap()
}

fn data(document: &Value) -> Option<String> {
    rated::data(&json!({"format": 1, "document": document}).to_string())
}

fn listened(state: &Listen, now: &Value, shape: &str, asks: &Value) -> (Value, Option<Shown>) {
    let checked = listen::check(state, now, || {
        Some(rated::Shape {
            fingerprint: shape.into(),
            ..Default::default()
        })
    });
    listen::shown(state, checked, || data(asks))
}

fn answer(shown: Option<Shown>) -> String {
    shown.unwrap().top.unwrap()[0].clone()
}

#[test]
fn the_listener_takes_the_answer_away_and_gives_it_back() {
    let none = Value::Null;
    let state = listener(&none);
    // The shape changed; an undo brings the checked one back.
    let (reply, shown) = listened(&state, &token("d", 2), "other", &none);
    assert_eq!(reply["stale"], true);
    assert_eq!(answer(shown), UNCHECKED);
    let (reply, shown) = listened(&state, &token("d", 3), "shape", &none);
    assert_eq!(reply["stale"], false);
    assert_eq!(answer(shown), READY);
    // Another open design, rated or not, and one with no rating at all.
    let (_, shown) = listened(&state, &token("e", 1), "shape", &none);
    assert_eq!(answer(shown), UNCHECKED);
    let (_, shown) = listened(&Listen::default(), &token("d", 1), "shape", &none);
    assert_eq!(answer(shown), UNCHECKED);
    // Back from it, the token is the one of the rating: its answer stands again (CamCraftLabs#1546).
    let (_, shown) = listened(&state, &token("d", 1), "shape", &none);
    assert_eq!(answer(shown), READY);
}

/// The same shape, but the design asks for something else: a new intent, or an undo that brings an
/// older requirement back.
#[test]
fn the_listener_sees_a_changed_requirement_or_intent() {
    let asked = json!({"requirement": "setups<=2"});
    let state = listener(&asked);
    let (_, shown) = listened(&state, &token("d", 2), "shape", &asked);
    assert_eq!(answer(shown), READY);
    for now in [
        json!({"requirement": "setups<=0"}),
        json!({"requirement": "setups<=2", "intent": {"material": "titanium-6al4v"}}),
        Value::Null,
    ] {
        let (reply, shown) = listened(&state, &token("d", 2), "shape", &now);
        assert_eq!(reply["stale"], true, "{now}");
        let shown = shown.unwrap();
        assert!(shown.status.contains("press Check part"), "{shown:?}");
        assert_eq!(answer(Some(shown)), UNCHECKED);
    }
    // Data that cannot be read never counts as the data of the rating.
    let checked = listen::check(&state, &token("d", 2), || {
        Some(rated::Shape {
            fingerprint: "shape".into(),
            ..Default::default()
        })
    });
    assert_eq!(answer(listen::shown(&state, checked, || None).1), UNCHECKED);
    // An emptied document is no document.
    assert_eq!(data(&json!({})), data(&Value::Null));
    assert_eq!(rated::data("not json"), None);
}

/// The answers fit the one row that each has, in every language.
#[test]
fn every_answer_fits_one_row() {
    let tags = CATALOGS.others.iter().map(|(tag, _)| *tag).chain(["en"]);
    for tag in tags {
        for (id, _) in CATALOGS.english {
            if id.starts_with("step.answer.") || *id == "step.count.open" {
                let text = CATALOGS.text(tag, id);
                assert!(text.chars().count() <= WIDTH, "{tag}: {id}: {text}");
            }
        }
    }
}
