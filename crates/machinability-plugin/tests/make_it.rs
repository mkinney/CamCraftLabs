//! The Make it tab (CamCraftLabs#1295): its dialog, its rows and the click that opens a why, and
//! the page of a design as SolidCraft exports it.
//! Provenance: our own tests and our own parts (tools/solidcraft-parts/make-it).

use machinability::Settings;
use machinability_plugin::list::{self, INFO_ROW, Saved, parse_saved};
use machinability_plugin::make_it::{
    self, ASK_ENTRY, ENTRY, FILE, MOST_FACES, Tab, answers, clicked, line_of, rows, schema, tab,
};
use machinability_plugin::manifest::{MAKE_BUTTONS, manifest};
use machinability_plugin::report::{Cell, screen};
use serde_json::{Value, json};

fn step(name: &str) -> String {
    let dir = env!("CARGO_MANIFEST_DIR");
    let path = format!("{dir}/../../data/machinability/{name}.step");
    std::fs::read_to_string(path).expect("step")
}

fn page_of(name: &str, params: &Value) -> machinability::worksheet::Sheet {
    let (a, _) = answers(params).expect("answers");
    make_it::sheet(&step(name), "part", &Settings::default(), &a).expect("sheet")
}

/// The ids and the texts of the tab's rows.
fn shown(tab: Option<&Tab>) -> Vec<(String, String)> {
    let cells = rows(tab);
    let text = |c: &Cell| match c {
        Cell::Text(s) => s.clone(),
        other => panic!("{other:?}"),
    };
    cells
        .chunks(3)
        .map(|c| {
            assert!(c.iter().all(|(p, _)| p.starts_with("/make/")), "{c:?}");
            (text(&c[0].1), text(&c[1].1))
        })
        .collect()
}

#[test]
fn the_dialog_asks_the_three_questions_and_keeps_the_answers() {
    let s = schema();
    let fields = s["properties"].as_object().expect("properties");
    assert_eq!(fields.len(), 3);
    for (_, f) in fields {
        assert_eq!(f["default"], "");
        assert_eq!(f["oneOf"].as_array().map(Vec::len), Some(3));
    }
    let (a, kept) = answers(&json!({"load": "yes", "wet": "no", "slide": ""})).expect("answers");
    assert_eq!((a.load, a.wet, a.slide), (Some(true), Some(false), None));
    assert_eq!(kept, json!({"load": "yes", "wet": "no", "slide": ""}));
    // A script may leave them out: the page then keeps the material of the settings.
    assert!(!answers(&json!({})).expect("answers").0.any());
    for bad in [json!({"wet": "perhaps"}), json!({"wet": 1})] {
        let e = answers(&bad).expect_err("refused");
        assert!(e.starts_with("wet: "), "{e}");
    }
}

#[test]
fn the_page_of_an_exported_design_is_the_page_of_the_command() {
    for name in ["bracket", "spacer_block", "soft_jaw", "knob", "cover"] {
        let s = page_of(&format!("make-it/{name}"), &json!({}));
        assert!(s.ready, "{name}");
        let path = format!(
            "{}/../../data/machinability/make-it/{name}.brep.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let b = machinability::reader::load(&path).expect("facts");
        let (none, _) = answers(&json!({})).expect("answers");
        let cli = machinability::worksheet::make("part", &b, &Settings::default(), &none);
        let cli = cli.expect("sheet");
        let text = |s| machinability::worksheet::words::text(s, true);
        assert_eq!(text(&s), text(&cli), "{name}");
    }
    let s = page_of("make-it/cover", &json!({"load": "yes", "wet": "yes"}));
    assert_eq!(s.material, "stainless-304");
}

#[test]
fn a_click_opens_the_why_of_one_line_and_closes_it() {
    let t = tab(&page_of("make-it/bracket", &json!({})));
    let closed = shown(Some(&t));
    // A heading opens nothing.
    assert_eq!(clicked(&t, 0), t);
    let n = t
        .lines
        .iter()
        .position(|l| l.text.starts_with("1. "))
        .expect("step 1");
    let opened = clicked(&t, n);
    let open = shown(Some(&opened));
    assert!(open.len() > closed.len());
    let more: Vec<&str> = open
        .iter()
        .filter(|r| !closed.contains(r))
        .map(|(id, _)| id.as_str())
        .collect();
    let id = format!("m{n}");
    assert!(more.iter().all(|m| *m == id), "{more:?}");
    assert_eq!(line_of(&id), Some(n));
    // Another line closes this one, and the same line again closes itself.
    assert_eq!(clicked(&opened, n + 1).open, Some(n + 1));
    assert_eq!(clicked(&opened, n), t);
    assert_eq!(clicked(&t, 10_000), t);
}

#[test]
fn the_rows_of_the_other_tables_are_no_lines_of_the_page() {
    for row in [
        "r1|0.1",
        "g2|0.3",
        "4|0.1",
        "m",
        "mx",
        INFO_ROW,
        list::CHECKS_ROW,
        "",
    ] {
        assert_eq!(line_of(row), None, "{row}");
    }
    assert_eq!(list::kind("m3"), None);
}

#[test]
fn the_tab_is_kept_with_the_panel_and_an_old_panel_has_none() {
    let first = shown(None);
    assert!(first.iter().all(|(id, _)| id == INFO_ROW));
    let old = json!({"model": {"rules": [], "radius": 1.0}});
    let old = serde_json::to_vec(&old).expect("json");
    let mut saved: Saved = parse_saved(&old).expect("reads").expect("a panel");
    assert_eq!(saved.model.make_it, None);
    saved.model.make_it = Some(tab(&page_of("make-it/bracket", &json!({}))));
    let bytes = serde_json::to_vec(&saved).expect("json");
    assert_eq!(parse_saved(&bytes), Ok(Some(saved.clone())));
    let drawn = screen(&saved);
    assert!(drawn.iter().any(|(p, _)| p.starts_with("/make/20/")));
}

#[test]
fn a_part_with_many_faces_is_refused_with_the_number() {
    assert_eq!(make_it::few(MOST_FACES), Ok(()));
    let e = make_it::few(MOST_FACES + 1).expect_err("too many faces");
    assert!(
        e.contains("151 faces") && e.contains("at most 150 faces"),
        "{e}"
    );
}

#[test]
fn the_button_opens_the_dialog_and_the_dialog_is_a_job() {
    let m = manifest("1.2.3").expect("manifest");
    let all = m["runtime"]["entries"].as_array().expect("entries");
    let entry = |n: &str| all.iter().find(|e| e["name"] == n).expect("entry");
    assert_eq!(MAKE_BUTTONS[0].0, ASK_ENTRY);
    assert_eq!(entry(ASK_ENTRY)["effect"], "read");
    assert_eq!(entry(ENTRY)["job"], true);
    assert_eq!(entry(ENTRY)["input_schema"]["title"], "Make it");
    assert!(FILE.ends_with(".html"));
}
