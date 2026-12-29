//! The tab All (CamCraftLabs#1415) on real parts: one line for each rule in the order of the
//! steps, the details of the chosen line, and nothing lost: **Show all** lists every finding, every
//! tip and the score.
//! Provenance: our own tests on our own parts.

use moldability_plugin::kept::Kept;
use moldability_plugin::overview::{chosen, title};
use moldability_plugin::report::{NONE_ROW, is_info_row};
use moldability_plugin::text::t;
use moldability_plugin::{Checked, check, options, select_params};
use plugin_panel::width::of;
use plugin_panel::{Cell, WIDTH};
use serde_json::json;
use std::collections::BTreeSet;

mod table;
use table::{all_shown, table};

fn checked(name: &str) -> Checked {
    let path = format!(
        "{}/../../data/mold/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let s = options::settings(&json!({})).expect("settings");
    check(&text, &s, &["Body1".into()], &[]).expect("check")
}

fn details(cells: &[(String, Cell)]) -> Vec<(String, String)> {
    table(cells, "findings").into_values().collect()
}

/// The numbers of the findings and tips in the details.
fn listed(cells: &[(String, Cell)]) -> BTreeSet<usize> {
    let rows = details(cells);
    let of = |id: &str| id.split('|').next().and_then(|n| n.parse().ok());
    rows.iter().filter_map(|(id, _)| of(id)).collect()
}

fn choose(p: &Kept, line: usize) -> Kept {
    Kept {
        chosen: Some(line),
        ..p.clone()
    }
}

#[test]
fn the_lines_are_the_steps_in_order_then_notes_and_tips() {
    let c = checked("wall");
    let p = &c.panel;
    let steps = &p.steps.list;
    assert!(steps.len() > 1 && p.overview.len() > steps.len());
    for (k, (e, s)) in p.overview.iter().zip(steps).enumerate() {
        // The step's number stands before its title (CamCraftLabs#1512).
        assert_eq!(e.line.cells[0], format!("{}. {}", k + 1, s.title));
        assert_eq!(e.numbers.len(), s.count);
        let bad = if s.to_fix { "Must fix" } else { "Costly" };
        assert_eq!(e.line.cells[2], bad);
    }
    let fixes: Vec<&str> = p
        .overview
        .iter()
        .map(|e| e.line.cells[3].as_str())
        .collect();
    assert_eq!(
        fixes[..3],
        [
            "By hand",
            "After step 1, or fix it now",
            "After step 2, or fix it now"
        ]
    );
    for e in &p.overview[steps.len()..] {
        assert!(["Note", "Tip"].contains(&e.line.cells[2].as_str()), "{e:?}");
    }
    // Every finding and every tip is in exactly one line.
    let all: Vec<usize> = p.overview.iter().flat_map(|e| e.numbers.clone()).collect();
    let whole = c.check.report.findings.len() + c.check.hints.len();
    assert_eq!(all.len(), whole);
    assert_eq!(
        all.into_iter().collect::<BTreeSet<_>>(),
        (1..=whole).collect()
    );
    // The names are plain, and no row is longer than the panel.
    let names = mold::rules::rules().expect("rules");
    assert_eq!(title(&names, "MOLD-WALL"), steps[0].title);
    for (path, cell) in &p.cells() {
        assert!(!path.starts_with("/overview/"), "one list: {path}");
        if let (true, Cell::Text(t)) = (path.ends_with("/text"), cell) {
            assert!(of(t) <= WIDTH, "{path}: {t}");
        }
    }
}

#[test]
fn the_details_follow_the_chosen_line() {
    let c = checked("wall");
    let p = &c.panel;
    let lines: BTreeSet<&String> = p.overview.iter().map(|e| &e.line.id).collect();
    let shut = details(&p.cells());
    let opened = |id: &String| !is_info_row(id) && !lines.contains(id);
    assert!(
        !shut.iter().any(|(id, _)| opened(id)),
        "none is chosen: {shut:?}"
    );
    let findings: Vec<&String> = p
        .findings
        .iter()
        .chain(&p.hints)
        .map(|(id, _)| id)
        .collect();
    // The material by its name, never by its id (CamCraftLabs#1512).
    let material = moldability_plugin::choices::material_name("pp").expect("material name");
    let score = |cells: &[(String, Cell)]| {
        let all: Vec<String> = details(cells).into_iter().map(|(_, t)| t).collect();
        all.join(" ").contains(&format!("material {material}"))
    };
    assert!(score(&p.cells()));
    for (k, e) in p.overview.iter().enumerate() {
        // A click on the line, and on any row of its details, chooses the same line.
        assert_eq!(chosen(&p.overview, &e.line.id), Some(k), "{e:?}");
        let cells = choose(p, k).cells();
        assert!(score(&cells));
        // Every place of the line stands under it, and none of another line.
        let rows: Vec<String> = details(&cells).into_iter().map(|(id, _)| id).collect();
        for id in &findings {
            let own = chosen(&p.overview, id) == Some(k);
            assert_eq!(own || lines.contains(id), rows.contains(id), "{e:?}: {id}");
        }
        for other in &p.overview {
            assert!(rows.contains(&other.line.id), "the other lines stay");
        }
        // The line selects the faces of its findings.
        if !e.line.id.ends_with('|') {
            select_params(&e.line.id, &["Body1".into()]).expect("select");
        }
    }
    assert_eq!(chosen(&p.overview, NONE_ROW), None);
    assert_eq!(chosen(&p.overview, "999|0.1"), None);
}

#[test]
fn show_all_loses_nothing() {
    for name in ["wall", "boss", "undercut", "clean"] {
        let c = checked(name);
        let whole = c.check.report.findings.len() + c.check.hints.len();
        let every: BTreeSet<usize> = (1..=whole).collect();
        assert_eq!(listed(&all_shown(&c.panel)), every, "{name}");
        // A panel that a version before the table kept shows everything too.
        let mut old = serde_json::to_value(&c.panel).expect("json");
        // A version before the lines kept neither the overview nor the flag that says
        // the panel keeps them (CamCraftLabs#1498).
        for key in ["overview", "chosen", "all", "lines"] {
            old.as_object_mut().expect("object").remove(key);
        }
        let old: Kept = serde_json::from_value(old).expect("an old panel reads");
        assert_eq!(listed(&old.cells()), every, "{name}");
    }
}

#[test]
fn a_part_with_nothing_to_fix_says_so() {
    let p = Kept {
        findings: vec![(NONE_ROW.into(), "No problems found.".into())],
        ..Kept::default()
    };
    let rows = details(&p.cells());
    assert!(
        rows.iter().any(|(_, t)| t == "No problems found."),
        "{rows:?}"
    );
    assert!(rows.iter().all(|(id, _)| is_info_row(id)));
}

/// A clean check keeps its lines: the tab All says what its buttons do or why they are grey, not
/// "Press Check part first" (CamCraftLabs#1498, review of #1499: the empty overview of a clean
/// check stood for a panel of an older version).
#[test]
fn a_clean_check_does_not_ask_to_check_again() {
    let path = format!(
        "{}/../../data/mold/solidcraft/clean.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let s =
        options::settings(&json!({"process": "rubber", "material": "rubber"})).expect("settings");
    let c = check(&text, &s, &["Body1".into()], &[]).expect("check");
    let p = &c.panel;
    assert!(p.lines, "the panel of a check keeps the lines");
    assert!(
        p.overview.is_empty(),
        "a clean part has no lines: {:?}",
        p.overview
    );
    let said = p.say();
    assert_ne!(
        said[1],
        vec![t("step.press").to_string()],
        "the tab All says the truth: {:?}",
        said[1]
    );
    for (line, button) in said[1]
        .iter()
        .zip([t("button.fix-draft"), t("button.fix-corners")])
    {
        assert!(line.starts_with(&format!("{button}: ")), "{line}");
    }
}

/// A panel of an older version, and one that no check has filled, still say to press Check part
/// first (CamCraftLabs#1498).
#[test]
fn an_older_panel_asks_to_check_again() {
    let none = Kept::default();
    assert!(!none.lines);
    assert_eq!(none.say()[1], vec![t("step.press").to_string()]);
    // A kept panel of an older version has no `lines` field at all.
    let mut value = serde_json::to_value(&none).expect("value");
    value.as_object_mut().expect("object").remove("lines");
    let bytes = serde_json::to_vec(&value).expect("bytes");
    let old = moldability_plugin::kept::parse(&bytes).expect("parse");
    assert!(!old.lines);
    assert_eq!(old.say()[1], vec![t("step.press").to_string()]);
}

/// A panel with lines that a build before the flag kept has its lines still: it does not ask for a check
/// while its buttons are on, and lists no finding twice (CamCraftLabs#1498).
#[test]
fn a_panel_with_lines_and_no_flag_is_not_an_older_one() {
    for name in ["wall", "boss", "undercut"] {
        let c = checked(name);
        assert!(!c.panel.overview.is_empty(), "{name}");
        let mut value = serde_json::to_value(&c.panel).expect("json");
        value.as_object_mut().expect("object").remove("lines");
        let kept: Kept = serde_json::from_value(value).expect("the panel reads");
        assert!(!kept.lines);
        assert_eq!(kept.say(), c.panel.say(), "{name}");
        assert_eq!(kept.cells(), c.panel.cells(), "{name}");
    }
}

/// A step that waits for another offers the fix now only when it has one to make itself
/// (CamCraftLabs#1512): a two-body design refuses an automatic plan, so no row of its tab All may
/// say "or fix it now" while its button is unavailable.
#[test]
fn a_two_body_design_offers_no_fix_now() {
    let path = format!(
        "{}/../../data/mold/solidcraft/draft.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let s = options::settings(&json!({})).expect("settings");
    let bodies = ["A".to_string(), "B".to_string()];
    let c = check(&text, &s, &bodies, &[]).expect("check");
    let mut dependent = 0;
    for e in &c.panel.overview {
        let fix = e.line.cells[3].as_str();
        if fix.starts_with("After step") {
            dependent += 1;
            assert!(
                !fix.contains("or fix it now"),
                "a two-body design has no fix to make now: {fix}"
            );
        }
    }
    assert!(
        dependent > 0,
        "the draft fixture has no dependent step to test the fix-now suffix"
    );
}
