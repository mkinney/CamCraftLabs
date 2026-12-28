//! The buttons that cannot work now are grey, and the panel says why: on real parts, for each step
//! and each kind of row, for several bodies, a changed design and a panel of an older version.
//! Provenance: our own tests on parts drawn for this repository.

use machinability::Settings;
use machinability_plugin::list::{FIXABLE, Saved};
use machinability_plugin::listen;
use machinability_plugin::on::{self, Design};
use machinability_plugin::report::{Cell, LAYOUT, screen};
use machinability_plugin::steps::{BACK, FIX, NEXT, OTHER, WHY};
use plugin_panel::switch::{path, switched};
use serde_json::json;
use std::collections::BTreeMap;

fn saved(name: &str, bodies: usize) -> Saved {
    let p = format!(
        "{}/../../data/machinability/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"));
    let names: Vec<String> = (1..=bodies).map(|n| format!("Part {n}")).collect();
    let rated = machinability_plugin::rate(&text, &Settings::default(), &names, &[]);
    Saved::new(rated.expect("rated").model, "")
}

fn demo() -> Saved {
    saved("machinability_demo", 1)
}

/// The flags as the panel gets them.
fn flags(s: &Saved) -> BTreeMap<String, bool> {
    let flag = |(path, cell): (String, Cell)| match cell {
        Cell::Flag(on) => Some((path.trim_start_matches("/on/").to_string(), on)),
        _ => None,
    };
    screen(s).into_iter().filter_map(flag).collect()
}

fn is_on(s: &Saved, entry: &str) -> bool {
    flags(s)[entry]
}

/// What `table` says, after the lines about its buttons that stand above it.
fn text(s: &Saved, table: &str) -> String {
    let above = match table {
        "step" => "/say-fix/",
        "findings" => "/say-all/",
        _ => "/none/",
    };
    let start = format!("/{table}/");
    let cells = screen(s);
    let of = |(path, cell): &(String, Cell)| match cell {
        Cell::Text(t) if path.starts_with(&start) && path.ends_with("/text") => Some(t.clone()),
        _ => None,
    };
    let say = |(path, cell): &(String, Cell)| match cell {
        Cell::Text(t) if path.starts_with(above) => Some(t.clone()),
        _ => None,
    };
    let mut all: Vec<String> = cells.iter().filter_map(say).collect();
    all.extend(cells.iter().filter_map(of));
    all.join(" ")
}

#[test]
fn every_button_that_can_be_grey_has_a_flag() {
    let mut all: Vec<&str> = switched(&LAYOUT).collect();
    all.sort_unstable();
    assert_eq!(all.len(), 10);
    let got = flags(&demo());
    assert_eq!(got.keys().map(String::as_str).collect::<Vec<_>>(), all);
    // Check part and Settings work in every design, so they have none.
    assert!(!got.contains_key("rate") && !got.contains_key("settings"));
}

#[test]
fn the_step_buttons_are_on_where_a_press_does_something() {
    let mut s = demo();
    let n = s.model.steps.as_ref().expect("steps").list.len();
    let mut one_way = 0;
    for at in 0..n {
        s.model.steps.as_mut().expect("steps").at = at;
        for entry in [BACK, NEXT, WHY, OTHER] {
            let works = s.model.steps.clone().expect("steps").press(entry).is_ok();
            assert_eq!(is_on(&s, entry), works, "step {at}: {entry}");
        }
        let steps = s.model.steps.as_ref().expect("steps");
        assert_eq!(is_on(&s, FIX), steps.way().is_some(), "step {at}");
        // Each grey button has its reason in the tab.
        let ways = steps.now().expect("step").ways.len();
        let said = text(&s, "step");
        assert_eq!(said.contains("There is no second way"), ways == 1, "{said}");
        assert!(said.contains(&format!("Step {} of {n}", at + 1)), "{said}");
        if ways == 0 {
            assert!(said.contains("No button "), "{said}");
        }
        one_way += usize::from(ways == 1);
    }
    assert!(one_way > 0, "the demo part has a step with one way");
}

#[test]
fn a_clean_part_has_only_the_make_it_page() {
    let got = flags(&saved("clean", 1));
    let on: Vec<&String> = got.iter().filter(|(_, on)| **on).map(|(e, _)| e).collect();
    assert_eq!(on, ["make-it-ask"]);
}

#[test]
fn a_row_turns_on_the_fixes_that_can_take_it() {
    let mut s = demo();
    assert!(is_on(&s, "fix-all") && is_on(&s, "show-all"));
    for entry in ["fix-row", "fix-like"] {
        assert!(!is_on(&s, entry), "{entry} without a chosen row");
    }
    let said = text(&s, "findings");
    assert!(said.starts_with("Fix all corners: "), "{said}");
    let rows: Vec<(String, String)> = s
        .model
        .rules
        .iter()
        .map(|r| (r.rule_id.clone(), r.id.clone()))
        .collect();
    let (mut with, mut without) = (0, 0);
    for (rule, row) in rows {
        let ways = s.model.on.as_ref().expect("on").ways(&row).len();
        s.chosen = Some(row);
        assert_eq!(is_on(&s, "fix-row"), ways > 0, "{rule}");
        assert_eq!(is_on(&s, "fix-like"), rule == FIXABLE, "{rule}");
        // What the button does, or why it is grey.
        let said = text(&s, "findings");
        assert!(said.starts_with("Fix chosen: "), "{rule}: {said}");
        let not = said.starts_with("Fix chosen: No button ");
        assert_eq!(not, ways == 0, "{rule}: {said}");
        let grey = said.contains("Fix all like it: ");
        assert_eq!(grey, rule != FIXABLE, "{rule}: {said}");
        with += usize::from(ways > 0);
        without += usize::from(ways == 0);
    }
    assert!(with > 0 && without > 0, "{with} {without}");
}

/// The round and the hole fixes take one body; a corner relief takes several.
#[test]
fn several_bodies_turn_the_round_off_and_say_why() {
    let mut s = saved("machinability_demo", 2);
    assert!(!is_on(&s, "fix-all"));
    let why = "need a design with one body; this one has 2.";
    assert!(text(&s, "findings").contains(why));
    let rule = s.model.rules.iter().find(|r| r.rule_id == FIXABLE);
    let row = rule.expect("sharp corners").id.clone();
    s.chosen = Some(row.clone());
    assert!(!is_on(&s, "fix-like"));
    let reliefs = |s: &Saved| {
        let ways = s.model.on.as_ref().expect("on").ways(&row).iter();
        ways.filter(|w| w.entry.starts_with("fix-relieve-")).count()
    };
    assert_eq!(reliefs(&s), reliefs(&demo()));
    assert_eq!(is_on(&s, "fix-row"), reliefs(&s) > 0);
    let said = text(&s, "findings");
    assert!(said.contains(why), "{said}");
    assert!(!said.contains("Fix chosen: rounds"), "{said}");
}

/// A corner whose walls are too narrow: no button rounds it, and the text has the reason.
#[test]
fn a_corner_that_is_too_narrow_is_not_offered() {
    let mut s = demo();
    let on = s.model.on.as_mut().expect("on");
    for r in &mut on.rows {
        r.ways.clear();
        r.why = Some("No button rounds a corner here: the wall is narrow.".into());
    }
    let said = text(&s, "findings");
    let why = "Fix all corners: No button rounds a corner here: the wall is narrow.";
    assert!(said.contains(why), "{said}");
    assert!(!is_on(&s, "fix-all"));
}

#[test]
fn a_part_with_many_faces_gets_no_page_and_the_tab_says_why() {
    let mut s = demo();
    assert!(is_on(&s, "make-it-ask"));
    let why = machinability_plugin::make_it::few(1000).expect_err("too many");
    s.model.on.as_mut().expect("on").no_page = Some(why.clone());
    assert!(!is_on(&s, "make-it-ask"));
    assert_eq!(text(&s, "make"), why);
}

/// The listener writes the flags of a design that changed, and of the rated one when it is back.
#[test]
fn a_changed_design_turns_the_fixes_off_and_an_undo_brings_them_back() {
    let s = demo();
    let before = flags(&s);
    let apply = |design| {
        let mut now = before.clone();
        for (p, cell) in on::changed(Some(&on::record(&s)), design) {
            let Cell::Flag(on) = cell else { panic!("{p}") };
            now.insert(p.trim_start_matches("/on/").to_string(), on);
        }
        now
    };
    assert_eq!(apply(Design::Rated), before);
    let changed = apply(Design::Changed);
    assert!(before[FIX] && !changed[FIX] && !changed["fix-all"]);
    assert!(changed[NEXT] && changed[WHY] && changed["show-all"]);
    let other = apply(Design::Other);
    let on: Vec<&String> = other
        .iter()
        .filter(|(_, on)| **on)
        .map(|(e, _)| e)
        .collect();
    assert_eq!(on, ["make-it-ask"]);
    // A click on the kept panel of a design that changed draws the same.
    let mut old = s.clone();
    old.model.steps.as_mut().expect("steps").old = true;
    assert_eq!(flags(&old), changed);
    assert_eq!(on::record(&old), on::record(&s));
    // Nothing was ever drawn: only the page can be asked for.
    let first = on::changed(Some(""), Design::Other);
    assert_eq!(first, [(path("make-it-ask"), Cell::Flag(true))]);
}

/// A panel of a version before the grey buttons left no record: there every button was on.
#[test]
fn without_a_record_the_buttons_of_the_rated_design_stay_on() {
    let all = |design| -> BTreeMap<String, bool> {
        let cells = on::changed(None, design).into_iter();
        let flag = |(p, cell)| match cell {
            Cell::Flag(on) => (p, on),
            _ => panic!("{p}"),
        };
        cells.map(flag).collect()
    };
    let rated = all(Design::Rated);
    assert!(rated.len() == 10 && rated.values().all(|on| *on));
    let changed = all(Design::Changed);
    assert_eq!(changed.len(), rated.len());
    assert!(!changed[&path("fix-all")] && changed[&path("show-all")]);
}

#[test]
fn the_listeners_reply_says_what_the_design_is() {
    for (reply, want) in [
        (json!({"rated": true, "stale": false}), Some(Design::Rated)),
        (json!({"rated": true, "stale": true}), Some(Design::Changed)),
        (
            json!({"rated": true, "state": "other_design"}),
            Some(Design::Other),
        ),
        (
            json!({"rated": false, "state": "not_rated"}),
            Some(Design::Other),
        ),
        (json!({"rated": false}), None),
    ] {
        assert_eq!(listen::design(&reply), want, "{reply}");
    }
}

/// A panel that a version before the grey buttons kept does not know what they can do: they are grey,
/// and the chosen line says to check first.
#[test]
fn a_panel_of_an_older_version_asks_for_a_check() {
    let mut json = serde_json::to_value(demo()).expect("json");
    json["model"].as_object_mut().expect("model").remove("on");
    let mut old: Saved = serde_json::from_value(json).expect("saved");
    old.chosen = Some(old.model.rules[0].id.clone());
    assert!(!is_on(&old, "fix-row") && !is_on(&old, "fix-all") && is_on(&old, "make-it-ask"));
    assert!(text(&old, "findings").contains("Press Check part first"));
}
