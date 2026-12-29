//! After **Make mold** the design is the finished mold, not the part (CamCraftLabs#1498): the panel says so
//! and that Undo leads back, instead of sending the user to check the mold as if it were the part.
//! Provenance: our own tests.

use moldability_plugin::kept::Kept;
use moldability_plugin::stale::{Last, SAY, Shown, changed};
use moldability_plugin::text::t;
use moldability_plugin::{make_mold, options};
use plugin_panel::Cell;
use serde_json::{Value, json};
use std::collections::BTreeMap;

const MADE: &str = "Made the mold: block 60 x 40 x 30 mm, 9 cuts, split at the parting plane. \
                    Undo to go back.";

fn token(design: &str, n: u32) -> Value {
    json!({"document_id": design, "revision": format!("r{n}")})
}

/// The panel of a mold that was planned for the boss part.
fn planned() -> Kept {
    let path = format!(
        "{}/../../data/mold/solidcraft/boss.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let step = std::fs::read_to_string(path).expect("step");
    let values = json!({"machine": "pim-150a", "material": "ps"});
    let s = options::settings(&values).expect("settings");
    let bodies = ["boss".to_string()];
    let made = make_mold::plan(&step, &s, options::machine(&values), None, &bodies, &[]);
    made.expect("plan").panel
}

/// The record after the button, read back as user storage keeps it.
fn record(p: &Kept) -> Last {
    let last = Last::new(&token("a", 1), Some("part".into()), &p.status).expect("record");
    let last = last.with_steps(&p.steps).with_buttons(&p.on());
    let last = last.with_say(p.say()).with_made(Some("mold".into()), MADE);
    Last::from_json(&last.to_json()).expect("reads")
}

fn draw(panel: &mut BTreeMap<String, Cell>, cells: Vec<(String, Cell)>) {
    panel.extend(cells);
}

/// The rows of `bind` that have a text, as one text.
fn text(panel: &BTreeMap<String, Cell>, bind: &str) -> String {
    let start = format!("/{bind}/");
    let mut rows: Vec<(usize, &str)> = Vec::new();
    for (path, cell) in panel {
        let Some(rest) = path.strip_prefix(&start) else {
            continue;
        };
        let (row, key) = rest.split_once('/').expect("row");
        if let (Cell::Text(x), true) = (cell, key == "text" || key == "label")
            && !x.is_empty()
        {
            rows.push((row.parse().expect("number"), x));
        }
    }
    rows.sort_unstable();
    let rows: Vec<&str> = rows.into_iter().map(|(_, x)| x).collect();
    rows.join(" ")
}

fn hear(last: &Last, n: u32, shape: &str) -> (Value, Shown) {
    let (reply, shown) = changed(Some(last), &token("a", n), || Some(shape.into()));
    (reply, shown.expect("shown"))
}

#[test]
fn the_panel_says_that_this_is_the_mold_and_undo_brings_the_check_back() {
    let p = planned();
    let last = record(&p);
    let mut panel = BTreeMap::new();
    draw(&mut panel, p.cells());
    let before: Vec<String> = ["summary", "step", "say-fix", "say-all", "say-mold"]
        .iter()
        .map(|b| text(&panel, b))
        .collect();

    let (reply, shown) = hear(&last, 2, "mold");
    assert_eq!(reply, json!({"checked": true, "stale": true, "mold": true}));
    assert_eq!(shown.status, MADE);
    draw(&mut panel, shown.cells);
    assert_eq!(
        text(&panel, "summary"),
        "The mold is made Undo: back to your part"
    );
    assert_eq!(text(&panel, "step"), t("mold.made.about"));
    for bind in SAY {
        assert_eq!(text(&panel, bind), "Undo: back to your part", "{bind}");
    }
    // Every button of the check is grey: none of them is for the mold.
    let on = |c: &Cell| *c == Cell::Flag(true);
    assert!(!panel.values().any(on));

    // Undo: the check of the part stands again, whole; redo: the mold. The status says that the
    // check is back rather than repeating the check's own line, whose blue claim the undo took
    // away (CamCraftLabs#1546).
    let (reply, shown) = hear(&last, 3, "part");
    assert_eq!(reply, json!({"checked": true, "stale": false}));
    assert_eq!(shown.status, t("status.check_back"));
    draw(&mut panel, shown.cells);
    let after: Vec<String> = ["summary", "step", "say-fix", "say-all", "say-mold"]
        .iter()
        .map(|b| text(&panel, b))
        .collect();
    assert_eq!(after, before);
    assert_eq!(hear(&last, 4, "mold").1.status, MADE);
}

/// A press on the mold says to undo first; it does not ask for a check of the mold.
#[test]
fn a_press_on_the_mold_says_undo_first() {
    let last = record(&planned());
    let now = token("a", 2);
    assert!(last.is_mold(&now, Some("mold")));
    let line = last.why_old(&now, Some("mold"));
    assert_eq!(
        line,
        "This is the finished mold, not your part. Press Undo first, then press Check part."
    );
    // A click after an undo keeps what was made: a redo is the mold again.
    let clicked = last
        .clone()
        .moved(&token("a", 3), "clicked")
        .expect("record");
    assert!(clicked.is_mold(&now, Some("mold")));
    assert_eq!(clicked.say, last.say);
}

/// Another change of the design, another design, and the mold that is opened again later (there is no
/// Undo then) are as before.
#[test]
fn only_the_mold_that_was_just_made_is_one() {
    let last = record(&planned());
    let stale = "The design has changed since this check: press Check part.";
    let (reply, shown) = hear(&last, 2, "other");
    assert_eq!(reply, json!({"checked": true, "stale": true}));
    assert_eq!(shown.status, stale);
    assert_eq!(last.why_old(&token("a", 2), Some("other")), stale);
    for (design, shape) in [("b", Some("mold")), ("a", None), ("a", Some("part"))] {
        assert!(
            !last.is_mold(&token(design, 1), shape),
            "{design} {shape:?}"
        );
    }
    // Without a mold nothing is one, also when SolidCraft cannot measure the design.
    let none = last.with_made(None, MADE);
    assert!(!none.is_mold(&token("a", 2), None));
}

/// A press on the mold (**Show all**, a line that opens, a step) draws no panel, so the record stays
/// that of the part; the status keeps what was made and says to undo first (CamCraftLabs#1503).
#[test]
fn a_press_on_the_mold_keeps_what_was_made() {
    let p = planned();
    let last = record(&p);
    let line = last.pressed(&token("a", 2), Some("mold"));
    assert_eq!(line, format!("{MADE} {}", t("mold.made.about")));
    let (_, shown) = hear(&last, 3, "part");
    // The undo says that the check is back (CamCraftLabs#1546).
    assert_eq!(shown.status, t("status.check_back"));
    // On another shape there is no mold to speak of.
    let stale = last.pressed(&token("a", 2), Some("other"));
    assert_eq!(stale, t("status.stale"));
}

/// The panel of the part that is drawn again after the undo keeps the mold: a redo says what was made,
/// and one more undo gives the check back (CamCraftLabs#1503).
#[test]
fn a_panel_drawn_again_keeps_the_mold_that_was_made() {
    let mut p = planned();
    let part = || Some("part".to_string());
    let draw_again = |p: &Kept, before: Last, n: u32| {
        let before = Some((before, p.language.clone()));
        let last = Last::drawn(before, p, &token("a", n), part()).expect("record");
        Last::from_json(&last.to_json()).expect("reads")
    };
    let mut last = record(&p);
    p.all = true;
    last = draw_again(&p, last, 3);
    p.mold = plugin_panel::lines::clicked(&p.mold, 1);
    last = draw_again(&p, last, 3);
    let _ = p.steps.press("step-why");
    last = draw_again(&p, last, 3);
    let (reply, shown) = hear(&last, 4, "mold");
    assert_eq!(reply, json!({"checked": true, "stale": true, "mold": true}));
    assert_eq!(shown.status, MADE);
    let (reply, shown) = hear(&last, 5, "part");
    assert_eq!(reply, json!({"checked": true, "stale": false}));
    // What the step said when it was drawn again, not the line of the first undo (CamCraftLabs#1546).
    assert_eq!(shown.status, p.status);
    // The check of another shape, or of another design, is not of the part of that mold.
    let before = |spoken: &str| Some((last.clone(), spoken.to_string()));
    let other = Last::drawn(before("en"), &p, &token("a", 6), Some("x".into()));
    assert_eq!(other.expect("record").made, None);
    let other = Last::drawn(before("en"), &p, &token("b", 1), part());
    assert_eq!(other.expect("record").made, None);
    // Nor is the check in another language: what was made is said in the first one (CamCraftLabs#1504).
    let other = Last::drawn(before("de"), &p, &token("a", 6), part());
    assert_eq!(other.expect("record").made, None);
    let same = Last::drawn(before("en"), &p, &token("a", 6), part());
    assert!(same.expect("record").made.is_some());
}

/// The kept panel in the work folder says the same after the undo as the record: **Show all** draws it
/// again without a selection (CamCraftLabs#1546). The run is wasm glue, so its source is held.
#[test]
fn the_kept_panel_does_not_say_blue_after_the_undo() {
    let source = include_str!("../src/component/make.rs");
    let at = |what: &str| source.find(what).unwrap_or_else(|| panic!("{what}"));
    let made = at("last.with_made(");
    let said = at("planned.panel.status = last.status.clone();");
    assert!(made < said && said < at("write_kept(&planned.panel)?;"));
}

/// The sequence that CI clicks through in SolidCraft expects the line that the plan of its design gives.
#[test]
fn the_sequence_on_the_mold_expects_the_line_of_its_plan() {
    let root = env!("CARGO_MANIFEST_DIR");
    let read = |path: &str| std::fs::read_to_string(format!("{root}/{path}")).expect("a file");
    let sequence: Value =
        serde_json::from_str(&read("sequence-tests/redraw-after-make-mold.json")).expect("json");
    let step = read("../../data/mold/solidcraft/draft.step");
    let values = sequence["steps"][0]["params"].clone();
    let s = options::settings(&values).expect("settings");
    let bodies = ["Body1".to_string()];
    let machine = options::machine(&values);
    let planned = make_mold::plan(&step, &s, machine, None, &bodies, &[]).expect("plan");
    let made = make_mold::status(&planned.made.plan);
    let line = format!("{made} {}", t("mold.made.about"));
    let steps = sequence["steps"].as_array().expect("steps");
    let told: Vec<&Value> = steps
        .iter()
        .map(|s| &s["expect"]["status"])
        .filter(|x| !x.is_null())
        .collect();
    assert_eq!(told.len(), 6);
    for x in told {
        assert!(
            *x == json!(made) || *x == json!(line),
            "{x}\n{made}\n{line}"
        );
    }
}
