//! The panel of a design that no check has filled, also as the listener draws it, which cannot clear the
//! panel (CamCraftLabs#1498): it is whole, and no row of what stood there before is left.
//! Provenance: our own tests.

use machinability::text::with_language;
use moldability_plugin::kept::{Failed, failed_cells, first_cells, unchecked_cells};
use moldability_plugin::layout::LAYOUT;
use moldability_plugin::mold_tab;
use moldability_plugin::text::{LANGUAGES, t};
use plugin_panel::{Cell, switch};
use serde_json::json;
use std::collections::BTreeMap;

/// The texts that the panel shows after `draws`, each over the one before.
fn shown(draws: &[&[(String, Cell)]]) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (path, cell) in draws.iter().copied().flatten() {
        if let Cell::Text(t) = cell
            && !path.ends_with("/id")
        {
            out.insert(path.clone(), t.clone());
        }
    }
    out.retain(|_, t| !t.is_empty());
    out
}

#[test]
fn the_listener_draws_over_all_that_stood_there() {
    // The listener draws the first lines of the tab Mold: they are the same rows as in the whole tab.
    let tab = mold_tab::top();
    let whole = first_cells(&mold_tab::first(), None);
    assert!(mold_tab::first().lines.starts_with(&tab.lines));
    let over = unchecked_cells(None, &json!({}), &tab, Some(""), None);
    assert_eq!(shown(&[&whole, &over]), shown(&[&whole]));
    let long = "There is no part in this design, and this reason is long. ".repeat(6);
    let empty = json!({"document_id": "a", "revision": "r:1"});
    let later = json!({"document_id": "a", "revision": "r:9"});
    let other = json!({"document_id": "b", "revision": "r:1"});
    let failed = Failed::new(&empty, (&long, &long), None, &[]);
    let failure = failed_cells(&long, &long);
    let first = first_cells(&tab, None);
    let at_start = unchecked_cells(None, &empty, &tab, Some(""), None);
    assert_eq!(shown(&[&at_start]), shown(&[&first]));
    // The reason stays on its own design, and goes whole from another one.
    let same = unchecked_cells(Some(&failed), &later, &tab, Some("Not checked"), None);
    assert_eq!(shown(&[&failure, &same]), shown(&[&failure]));
    let gone = unchecked_cells(Some(&failed), &other, &tab, Some("Not checked"), None);
    assert_eq!(shown(&[&failure, &gone]), shown(&[&first]));
    // Without the empty rows some would be left.
    assert_ne!(shown(&[&failure, &first]), shown(&[&first]));
    let cleared = unchecked_cells(Some(&failed), &other, &tab, None, None);
    // One rule (CamCraftLabs#1597): the page also turns every button that can be grey off, as the
    // layout names them; the whole first page alone carries no flags.
    let mut want = first.clone();
    want.extend(switch::cells(switch::switched(&LAYOUT), false));
    assert_eq!(cleared, want);
}

/// The rows of a reason are counted, not drawn, to empty them (CamCraftLabs#1538): none is left, in
/// whatever language the reason and the page after it are.
#[test]
fn no_row_of_a_reason_in_another_language_is_left() {
    let (a, b) = (json!({"document_id": "a"}), json!({"document_id": "b"}));
    let tab = mold_tab::top();
    let tags = || LANGUAGES.iter().map(|(tag, _)| *tag).chain(["en"]);
    for made in tags() {
        for (problem, todo) in [("P.", "T."), ("A long reason. ", "What to do. ")] {
            let (problem, todo) = (problem.repeat(20), todo.repeat(20));
            let failed = with_language(made, || Failed::new(&a, (&problem, &todo), None, &[]));
            let failure = with_language(made, || failed_cells(&problem, &todo));
            let noted = with_language(made, || t("status.not_checked"));
            for now in tags() {
                let page = || unchecked_cells(Some(&failed), &b, &tab, Some(noted), None);
                let gone = with_language(now, page);
                let first = with_language(now, || first_cells(&tab, None));
                let left = shown(&[&failure, &gone]);
                assert_eq!(left, shown(&[&first]), "{made}, then {now}");
                // The record has its rows counted; one of an older version has none, and the same page.
                assert!(failed.rows.is_some());
                let mut old = serde_json::to_value(&failed).expect("json");
                old.as_object_mut().expect("an object").remove("rows");
                let old: Failed = serde_json::from_value(old).expect("reads");
                assert_eq!(old.rows, None);
                let page = || unchecked_cells(Some(&old), &b, &tab, Some(noted), None);
                assert_eq!(with_language(now, page), gone, "{made}, then {now}");
            }
        }
    }
}

/// The reason of a failed check is about the design that failed (CamCraftLabs#1546): one that gets a body is
/// no longer without a part. An Undo brings the reason back, and neither page leaves a row in the other.
#[test]
fn a_reason_goes_when_the_design_gets_a_body_and_comes_back_with_an_undo() {
    let now = json!({"document_id": "a", "revision": "r:1"});
    let (tab, whole) = (mold_tab::top(), mold_tab::first());
    let first = first_cells(&whole, None);
    let noted = Some(t("status.not_checked"));
    for (problem, todo) in [("P.", "T."), ("A long reason. ", "What to do. ")] {
        let (problem, todo) = (problem.repeat(20), todo.repeat(20));
        let failed = Failed::new(&now, (&problem, &todo), Some(String::new()), &first);
        // As the user storage keeps it.
        let text = serde_json::to_string(&failed).expect("json");
        let failed: Failed = serde_json::from_str(&text).expect("reads");
        let draw = |shape: Option<&str>| {
            let failed = failed.clone().as_of(&now, || shape.map(String::from));
            unchecked_cells(Some(&failed), &now, &tab, noted, None)
        };
        let failure = failed_cells(&problem, &todo);
        let (same, body) = (draw(Some("")), draw(Some("Body1")));
        assert_eq!(shown(&[&failure, &same]), shown(&[&failure]));
        let page = first_cells(&tab, None);
        assert_eq!(shown(&[&failure, &body]), shown(&[&page]));
        // The Undo, also over the whole first page, which the step into the workspace draws.
        assert_eq!(shown(&[&failure, &body, &same]), shown(&[&failure]));
        assert_eq!(shown(&[&first, &same]), shown(&[&failure]));
        // A design that cannot be measured says nothing against the reason.
        assert_eq!(draw(None), same);
        // The shape is read only for the design that failed.
        let other = json!({"document_id": "b"});
        let kept = failed.clone().as_of(&other, || panic!("read"));
        assert_eq!(kept, failed);
    }
}

/// The glue keeps the reason with the shape, and compares the shape before it draws the reason again.
#[test]
fn the_glue_compares_the_shape_of_a_failed_check() {
    let source = include_str!("../src/component/drawn.rs");
    assert!(source.contains("Failed::new(&token()?, (problem, todo), fingerprint(), &page)"));
    let first = source.split("pub(super) fn first(").nth(1).expect("first");
    let asked = first.find("f.as_of(now, fingerprint)").expect("asked");
    assert!(asked < first.find("unchecked_cells(").expect("drawn"));
}

/// SolidCraft v0.75.0 lets a listener write cells and refuses `clear-data`: the whole panel then says
/// "could not refresh". So only the step into the workspace clears it.
#[test]
fn the_listener_does_not_clear_the_panel() {
    let source = include_str!("../src/component/drawn.rs");
    let first = source.split("pub(super) fn first(").nth(1).expect("first");
    let first = first.split("\n}\n").next().expect("its end");
    assert_eq!(first.matches("clear_data(").count(), 1);
    assert!(first.contains("if entered {\n        ui::clear_data(PANEL)?;"));
    let source = include_str!("../src/component/changed.rs");
    let changed = source.split("fn changed(").nth(1).expect("changed");
    let changed = changed.split("\n}\n").next().expect("its end");
    // Nor may it show a panel that the user closed.
    assert_eq!(changed.matches("show_panel(").count(), 1);
    assert!(changed.contains("if entered {\n"));
    let shows = changed.split("if entered {\n").nth(1).expect("the step in");
    assert!(
        shows
            .split('}')
            .next()
            .expect("its end")
            .contains("show_panel(PANEL, true)")
    );
    for press in ["clear_data(", " draw(", " status(", " draw_kept("] {
        assert!(!changed.contains(press), "{press}");
    }
}
