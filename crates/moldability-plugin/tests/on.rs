//! The buttons that cannot work now are grey, and the tab Make mold: what is missing, its steps
//! with their full texts, and why a press made no mold.
//! Provenance: our own tests on parts drawn for this repository.

use moldability_plugin::kept::{Kept, first_cells, parse};
use moldability_plugin::layout::LAYOUT;
use moldability_plugin::stale::{Last, changed};
use moldability_plugin::{make_mold, manifest, mold_tab, options};
use plugin_panel::lines::{Tab, clicked};
use plugin_panel::{Cell, switch};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn step(name: &str) -> String {
    let p = format!(
        "{}/../../data/mold/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

/// The panel of a check with the dialog `values`, completed as the component does.
fn panel(name: &str, values: &Value) -> Kept {
    let s = options::settings(values).expect("settings");
    let bodies = [name.to_string()];
    let mut p = moldability_plugin::check(&step(name), &s, &bodies, &[])
        .expect("check")
        .panel;
    let missing = mold_tab::missing(&s, options::machine(values), None, 1, 0);
    p.mold_ready = missing.is_empty();
    p.mold = mold_tab::tab(&s.process, missing, None);
    p
}

fn flags(cells: Vec<(String, Cell)>) -> BTreeMap<String, bool> {
    let flag = |(path, cell): (String, Cell)| match cell {
        Cell::Flag(on) => Some((path.trim_start_matches("/on/").to_string(), on)),
        _ => None,
    };
    cells.into_iter().filter_map(flag).collect()
}

fn on(cells: Vec<(String, Cell)>) -> Vec<String> {
    let all = flags(cells).into_iter();
    all.filter(|(_, on)| *on).map(|(e, _)| e).collect()
}

fn lines(tab: &Tab) -> Vec<&str> {
    tab.lines.iter().map(|l| l.text.as_str()).collect()
}

fn machine() -> Value {
    json!({"machine": "pim-150a", "material": "ps"})
}

#[test]
fn every_button_but_the_two_at_the_top_can_be_grey() {
    let all: Vec<&str> = switch::switched(&LAYOUT).collect();
    let want = [
        "step-fix",
        "step-other",
        "step-back",
        "step-next",
        "step-why",
        "fix-draft",
        "fix-corners",
        "show-all",
        "make-mold",
    ];
    assert_eq!(all, want);
    assert_eq!(flags(panel("draft", &json!({})).cells()).len(), all.len());
}

#[test]
fn a_button_is_on_where_a_press_does_something() {
    for name in ["clean", "draft", "wall", "boss"] {
        let mut p = panel(name, &json!({}));
        for at in 0..p.steps.list.len().max(1) {
            p.steps.at = at;
            let got = flags(p.cells());
            for entry in ["step-back", "step-next", "step-why", "step-other"] {
                let works = p.steps.clone().press(entry).is_ok();
                assert_eq!(got[entry], works, "{name}, step {at}: {entry}");
            }
            assert_eq!(
                got["step-fix"],
                p.steps.button().is_ok(),
                "{name}, step {at}"
            );
            // The tab says why Fix this and Other way are grey.
            let said: Vec<String> = p.steps.lines().into_iter().map(|(_, t)| t).collect();
            let said = said.join(" ");
            if let Some(s) = p.steps.now() {
                let one = said.contains("There is no second way for this step.");
                assert_eq!(one, s.ways.len() == 1, "{name}, step {at}: {said}");
            }
        }
        let got = flags(p.cells());
        for fix in ["fix-draft", "fix-corners"] {
            let ways = p.steps.list.iter().flat_map(|s| &s.ways);
            let any = ways.filter_map(|w| w.entry.as_deref()).any(|e| e == fix);
            assert_eq!(got[fix], any, "{name}: {fix}");
        }
    }
    assert!(flags(panel("draft", &json!({})).cells())["fix-draft"]);
}

#[test]
fn make_mold_is_on_when_nothing_is_missing() {
    assert!(!flags(panel("boss", &json!({})).cells())["make-mold"]);
    let p = panel("boss", &machine());
    assert!(flags(p.cells())["make-mold"]);
    // All is well: nothing is said to be missing.
    assert!(!lines(&p.mold).contains(&"Missing before a mold can be made:"));
}

#[test]
fn the_tab_says_what_is_missing_and_opens_each_text() {
    let tab = panel("boss", &json!({})).mold;
    let text = lines(&tab);
    assert_eq!(
        text[..2],
        [
            "Missing before a mold can be made:",
            "No injection machine is chosen. Press Settings and choose one."
        ]
    );
    assert!(text[2].starts_with("Make mold builds the mold around your part"));
    assert_eq!(text[3], "1. Check that the mold fits");
    assert_eq!(text[7], "5. Split the mold");
    assert_eq!(text[8], "One Undo takes the mold back.");
    // Every step and everything that is missing has a full text; a heading has none.
    for (n, l) in tab.lines.iter().enumerate() {
        let open = clicked(&tab, n).open;
        assert_eq!(open.is_some(), ![0, 2, 8].contains(&n), "{}", l.text);
    }
    let why = tab.lines[1].why.as_deref().expect("why");
    assert!(
        why.starts_with("Choose the injection machine in Settings"),
        "{why}"
    );
}

#[test]
fn a_planned_mold_puts_its_numbers_in_the_steps() {
    let values = machine();
    let s = options::settings(&values).expect("settings");
    let bodies = ["boss".to_string()];
    let made = make_mold::plan(
        &step("boss"),
        &s,
        options::machine(&values),
        None,
        &bodies,
        &[],
    );
    let plan = made.expect("plan").made.plan;
    let tab = mold_tab::tab(&s.process, Vec::new(), Some(&plan));
    let more = |n: usize| tab.lines[n].why.clone().expect("text");
    assert!(more(2).contains(" %."), "{}", more(2));
    let [x, y, z] = make_mold::block_mm(&plan).map(plugin_panel::mm);
    assert!(
        more(3).ends_with(&format!("Here: {x} x {y} x {z} mm.")),
        "{}",
        more(3)
    );
    for piece in ["Sprue", "Gate", "Cavity vent land", "Dowel hole"] {
        assert_eq!(more(4).matches(piece).count(), 1, "{piece}: {}", more(4));
    }
    assert!(more(5).contains("Here: Z = "), "{}", more(5));
}

/// A refused press: its reason stands first and open, and the button goes grey until a new check.
#[test]
fn a_refused_mold_says_why_in_its_tab() {
    let mut tab = panel("boss", &machine()).mold;
    let before = tab.lines.len();
    mold_tab::told(&mut tab, "The mold does not fit (MOLD-SHOT): too small.");
    mold_tab::told(&mut tab, "The mold does not fit (MOLD-CLAMP): too weak.");
    assert_eq!(tab.lines.len(), before + 1);
    assert_eq!(tab.open, Some(0));
    assert!(tab.lines[0].text.starts_with("No mold was made."));
    let why = tab.lines[0].why.as_deref();
    assert_eq!(why, Some("The mold does not fit (MOLD-CLAMP): too weak."));
}

#[test]
fn a_process_without_a_mold_says_so_and_lists_no_steps() {
    let hollow = json!({"process": "rotational", "material": "hdpe"});
    let p = panel("clean", &hollow);
    assert!(!flags(p.cells())["make-mold"]);
    assert_eq!(p.mold.lines.len(), 2);
    assert!(
        p.mold.lines[1]
            .text
            .starts_with("There is no mold to make here")
    );
    let why = p.mold.lines[1].why.as_deref().expect("why");
    assert!(why.contains("Choose another process in Settings"), "{why}");
}

#[test]
fn before_the_first_check_the_steps_can_be_read_and_no_button_is_on() {
    let tab = mold_tab::first();
    let text = lines(&tab);
    assert_eq!(text[1], "This design is not checked yet: press Check part.");
    assert_eq!(
        text[2],
        "No injection machine is chosen. Press Settings and choose one."
    );
    assert!(text.contains(&"3. Build the block"));
    assert!(on(first_cells(&tab, None)).is_empty());
}

fn token(design: &str, n: u32) -> Value {
    json!({"document_id": design, "revision": format!("r{n}")})
}

/// Another shape or design turns every button that can be grey off, as the layout names them (one
/// shared rule, CamCraftLabs#1597), not only the ones the check turned on; the checked shape turns
/// the drawn ones on again. The record is read back as user storage keeps it.
#[test]
fn a_changed_design_turns_the_buttons_off_and_an_undo_brings_them_back() {
    let p = panel("draft", &machine());
    let last = Last::new(&token("a", 1), Some("one".into()), &p.status).expect("record");
    let last = last.with_steps(&p.steps).with_buttons(&p.on());
    let last = Last::from_json(&last.to_json()).expect("reads");
    let hear = |now: Value, shape: &str| {
        let shown = changed(Some(&last), &now, || Some(shape.into())).1;
        flags(shown.expect("shown").cells)
    };
    let drawn = on(p.cells());
    assert!(drawn.contains(&"step-fix".to_string()) && drawn.contains(&"make-mold".to_string()));
    let mut all: Vec<String> = switch::switched(&LAYOUT).map(String::from).collect();
    all.sort();
    for (now, shape) in [(token("a", 2), "two"), (token("b", 1), "one")] {
        let got = hear(now, shape);
        assert_eq!(got.keys().cloned().collect::<Vec<_>>(), all);
        assert!(got.values().all(|on| !on), "{got:?}");
    }
    let back = hear(token("a", 3), "one");
    assert_eq!(back.keys().cloned().collect::<Vec<_>>(), drawn);
    assert!(back.values().all(|on| *on), "{back:?}");
}

/// A record and a panel of a version before the grey buttons ask for a check: their steps would
/// stand without a button that works.
#[test]
fn a_panel_of_an_older_version_asks_for_a_check() {
    let p = panel("draft", &json!({}));
    let last = Last::new(&token("a", 1), Some("one".into()), &p.status).expect("record");
    let mut old = last.with_steps(&p.steps).to_json();
    old.as_object_mut().expect("record").remove("on");
    let old = Last::from_json(&old).expect("reads");
    let rows: Vec<&str> = old.step.iter().map(|(_, row)| row.as_str()).collect();
    assert_eq!(rows.join(" "), "Press Check part to see the steps.");
    let mut kept = serde_json::to_value(&p).expect("json");
    kept["mold"] = json!(["Make mold builds the mold around your part."]);
    assert_eq!(parse(kept.to_string().as_bytes()), None);
    assert_eq!(parse(&serde_json::to_vec(&p).expect("json")), Some(p));
}

#[test]
fn the_workspace_has_settings_and_the_report() {
    let m = manifest::manifest("1.2.3").expect("manifest");
    let w = &m["runtime"]["ui"]["workspaces"][0];
    assert_eq!(
        (&w["id"], &w["name"]),
        (&json!("moldability"), &json!("Moldability"))
    );
    assert_eq!(
        w["ribbon"][0]["groups"],
        json!([{"name": "Set up", "entries": ["settings"]},
            {"name": "Save", "entries": ["export-report"]}])
    );
    let title = manifest::entry_text("export-report").map(|(t, _)| t);
    assert_eq!(title, Some("Export report"));
    let entries = m["runtime"]["entries"].as_array().expect("entries");
    let report = entries.iter().find(|e| e["name"] == "export-report");
    assert_eq!(report.expect("entry")["model_group"], false);
    // An entry without fields runs at once: no dialog that only asks for OK.
    for e in entries {
        let schema = &e["input_schema"];
        let empty = schema["properties"]
            .as_object()
            .is_some_and(|p| p.is_empty());
        assert_eq!(
            schema["x-solidcraft-dialog"] == false,
            empty,
            "{}",
            e["name"]
        );
    }
    // A press in the ribbon is a press in the panel: the saved settings are used.
    let press = options::from_ribbon("export-report", json!({}));
    assert!(options::is_panel_event(&press));
    let own = json!({"process": "injection"});
    assert_eq!(options::from_ribbon("export-report", own.clone()), own);
    assert_eq!(options::from_ribbon("check", json!({})), json!({}));
}
