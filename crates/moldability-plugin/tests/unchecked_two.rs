//! CamCraftLabs#1597: two designs, both checked, with different findings (one with none),
//! switched twice. The panel holds one check, so after a check of the second design the first
//! shows the "not checked" state: no button that needs a check is on, every button that can be
//! grey is written off as the layout names them — one shared rule, not a list of buttons — and no
//! text of the other check stays. It is red without the repair.
//! Provenance: our own tests on parts drawn for this repository.

use machinability::text::with_language;
use machinability_plugin::rated::fingerprint;
use moldability_plugin::kept::Kept;
use moldability_plugin::layout::LAYOUT;
use moldability_plugin::options;
use moldability_plugin::stale::{self, Last, Page, Shown, heard};
use moldability_plugin::text::t;
use moldability_plugin::{check, steps};
use plugin_panel::{Cell, switch};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::convert::Infallible;

fn token(id: &str, revision: u32) -> Value {
    json!({"document_id": id, "revision": format!("r{revision}")})
}

fn shape(volume: f64) -> Option<String> {
    fingerprint(&json!({"bodies": [{"name": "Body1", "volume_mm3": volume}]}).to_string())
}

/// The check of `part` as SolidCraft keeps it: the record of the design `id` and the cells the
/// panel was drawn with.
fn checked(part: &str, id: &str, volume: f64) -> (Last, Vec<(String, Cell)>, Kept) {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../data/mold/solidcraft/{part}.step");
    let step = std::fs::read_to_string(&path).expect("the part");
    let values = json!({});
    let s = options::settings(&values).expect("settings");
    let checked = check(&step, &s, &["Body1".to_string()], &[]).expect("check");
    let mut panel = checked.panel;
    panel.complete(values, &s, 1, None);
    let last = panel.record(&token(id, 1), shape(volume)).expect("record");
    let last = Last::parse(&last.to_json().to_string()).expect("reads");
    (last, panel.cells(), panel)
}

/// The listener on the design `now`, as component/changed.rs runs it while the workspace stays
/// open: its reply, the cells it writes over the panel, and the status it says.
fn hear(last: &Last, now: &Value, volume: f64) -> (Value, Vec<(String, Cell)>, String) {
    let stored = || Ok::<_, Infallible>(Some(json!({})));
    let (reply, page) = heard(Some(last), now, false, stored, || shape(volume)).expect("no error");
    let Page::Over(Some(Shown { status, cells, .. })) = page else {
        panic!("the page of a design without its own check: {page:?}");
    };
    (reply, cells, status)
}

fn plain(text: &str) -> String {
    text.replace(' ', "")
}

/// The texts of the rows of the tab Fix, in row order: the other design's tests compare them this
/// way (other_design.rs), so the page before a check is compared as one text.
fn step_rows(cells: &[(String, Cell)]) -> String {
    let mut rows: BTreeMap<String, BTreeMap<String, &Cell>> = BTreeMap::new();
    for (path, cell) in cells {
        let mut parts = path.split('/').skip(1);
        if parts.next() != Some("step") {
            continue;
        }
        let row = parts.next().unwrap_or_default().to_string();
        let column = parts.next().unwrap_or_default().to_string();
        rows.entry(row).or_default().insert(column, cell);
    }
    rows.into_values()
        .filter_map(|row| {
            row.iter().find_map(|(column, cell)| match cell {
                Cell::Text(text) if column != "id" && !text.is_empty() => Some(plain(text)),
                _ => None,
            })
        })
        .collect()
}

/// The texts of the cells, without spaces: Japanese has none where a row ends.
fn words(cells: &[(String, Cell)]) -> Vec<String> {
    cells
        .iter()
        .filter_map(|(_, cell)| match cell {
            Cell::Text(text) => Some(text.replace(' ', "")),
            _ => None,
        })
        .collect()
}

/// The panel with the cells of the last drawing over the cells of the check before it: the way
/// out of a check clears only what the check wrote (CamCraftLabs#1597), so a button of the check
/// before may still stand.
fn screen(before: &[(String, Cell)], over: &[(String, Cell)]) -> BTreeMap<String, Cell> {
    let mut screen: BTreeMap<String, Cell> = before.iter().cloned().collect();
    screen.extend(over.iter().cloned());
    screen
}

/// The buttons that are on in the panel: none of them may need a check the design has not.
fn on(screen: &BTreeMap<String, Cell>) -> Vec<String> {
    screen
        .iter()
        .filter(|(path, cell)| path.starts_with("/on/") && matches!(cell, Cell::Flag(true)))
        .map(|(path, _)| path.clone())
        .collect()
}

/// Every button that can be grey has its flag written off, as the layout names them.
fn every_grey_button_is_off(cells: &[(String, Cell)]) {
    for entry in switch::switched(&LAYOUT) {
        let path = switch::path(entry);
        let flag = cells
            .iter()
            .find(|(p, _)| *p == path)
            .map(|(_, c)| c)
            .unwrap_or_else(|| panic!("{entry} has no flag of its own"));
        assert_eq!(*flag, Cell::Flag(false), "{entry} is not off");
    }
}

#[test]
fn two_designs_both_checked_switched_twice() {
    with_language("en", || {
        // A has findings of its own; B is clean, with none.
        let (_last_a, cells_a, panel_a) = checked("draft", "a", 100.0);
        let (last_b, cells_b, panel_b) = checked("clean", "b", 50.0);
        assert!(
            panel_a.findings.iter().any(|(id, _)| id != "none|"),
            "the draft part has findings: {:?}",
            panel_a.findings
        );
        assert!(
            panel_b.findings.iter().all(|(id, _)| id == "none|"),
            "the clean part has none: {:?}",
            panel_b.findings
        );
        // The panel holds one check: the check of B replaced the record of A and drew its panel.
        let press = t("step.press");
        for here in ["a", "b", "a"] {
            let volume = if here == "a" { 100.0 } else { 50.0 };
            let now = token(here, 3);
            let (reply, cells, status) = hear(&last_b, &now, volume);
            if here == "a" {
                // A without a current check: the panel shows only the "not checked" state.
                assert_eq!(reply, json!({"checked": false}), "round {here}");
                assert_eq!(status, t("status.other_design"), "round {here}");
                every_grey_button_is_off(&cells);
                let screen = screen(&cells_b, &cells);
                assert!(on(&screen).is_empty(), "a button is on: {screen:?}");
                let said = words(&cells);
                assert!(
                    said.contains(&press.replace(' ', "")),
                    "the panel does not say {press}: {said:?}"
                );
                // No text of A's own check stays: what A alone said (not B, not the shared tabs)
                // is gone, counts and findings text with it.
                let said_by_b = words(&cells_b);
                for text in words(&cells_a) {
                    if said_by_b.contains(&text) {
                        continue;
                    }
                    assert!(
                        !said.contains(&text),
                        "a text of the other check stays: {text}"
                    );
                }
                let (_, lines) = steps::first(Some(&json!({})));
                let first: String = lines.iter().map(|(_, text)| plain(text)).collect();
                assert_eq!(
                    step_rows(&cells),
                    first,
                    "the tab Fix is not the page before a check"
                );
            } else {
                // B has its own check: it comes back whole.
                assert_eq!(
                    reply,
                    json!({"checked": true, "stale": false}),
                    "round {here}"
                );
                let screen = screen(&cells_b, &cells);
                for entry in last_b.on.split_whitespace() {
                    let path = switch::path(entry);
                    assert!(
                        matches!(screen.get(&path), Some(Cell::Flag(true))),
                        "{entry} is not on again"
                    );
                }
            }
        }
        // The one shared rule of the presses (CamCraftLabs#1597): the design has a current check
        // only when the record is of it and of its shape.
        assert!(
            !stale::current(Some(&last_b), &token("a", 3), shape(100.0).as_deref()),
            "the record of B is not the check of A"
        );
        assert!(stale::current(
            Some(&last_b),
            &token("b", 3),
            shape(50.0).as_deref()
        ));
        assert!(!stale::current(None, &token("a", 1), None));
        assert!(
            !stale::current(Some(&last_b), &token("b", 3), shape(90.0).as_deref()),
            "another shape is no current check"
        );
    });
}
