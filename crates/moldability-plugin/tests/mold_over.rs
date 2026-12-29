//! The tab Mold while the design is not the checked one (CamCraftLabs#1512): its lines, which a click
//! could not open then, make room for one that says why, and an undo gives them back as they were. The
//! listener can only write over the rows of the panel, so each test writes over a drawn panel.
//! Provenance: our own tests on parts drawn for this repository.

use machinability_plugin::rated::fingerprint;
use moldability_plugin::kept::{Kept, first_cells};
use moldability_plugin::mold_rows::{kept as mold_of, over as mold_over};
use moldability_plugin::stale::{Last, changed};
use moldability_plugin::text::{CATALOGS, t};
use moldability_plugin::{mold_tab, options};
use plugin_panel::{Cell, WIDTH, lines, room};
use serde_json::{Value, json};
use std::collections::BTreeMap;

type Table = BTreeMap<String, Cell>;

/// The checked part `draft` with a machine, and the line of the tab Mold open that has the numbers.
fn panel(language: &str) -> Kept {
    let path = format!(
        "{}/../../data/mold/solidcraft/draft.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let step = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    machinability::text::with_language(language, || {
        let s = options::settings(&json!({})).expect("settings");
        let checked = moldability_plugin::check(&step, &s, &["Body1".to_string()], &[]);
        let mut p = checked.expect("check").panel;
        p.mold = mold_tab::tab(&s.process, mold_tab::missing(&s, None, None, 1, 0), None);
        p.mold.open = p.mold.lines.iter().rposition(|l| l.why.is_some());
        p
    })
}

fn token(id: &str, revision: u32) -> Value {
    json!({"document_id": id, "revision": format!("r{revision}")})
}

fn shape(volume: f64) -> Option<String> {
    fingerprint(&json!({"bodies": [{"name": "Body1", "volume_mm3": volume}]}).to_string())
}

fn draw(over: &mut Table, cells: Vec<(String, Cell)>) {
    over.extend(cells.into_iter().filter(|(p, _)| p.starts_with("/mold/")));
}

fn drawn(cells: Vec<(String, Cell)>) -> Table {
    let mut out = Table::new();
    draw(&mut out, cells);
    out
}

/// The rows with a text: (id, text, indent).
fn rows(table: &Table) -> Vec<(String, String, i64)> {
    let cell = |k: usize, column: &str| table.get(&format!("/mold/{k}/{column}"));
    let row = |k| match (cell(k, "id"), cell(k, "text"), cell(k, "indent")) {
        (Some(Cell::Text(id)), Some(Cell::Text(text)), Some(Cell::Integer(n))) => {
            Some((id.clone(), text.clone(), *n))
        }
        _ => None,
    };
    let all = (0..table.len() / 3).filter_map(row);
    all.filter(|(_, text, _)| !text.is_empty()).collect()
}

fn words(table: &Table) -> String {
    let texts: Vec<String> = rows(table).into_iter().map(|(_, text, _)| text).collect();
    texts.join(" ")
}

/// What the listener writes on the tab when the design is `now` with the shape `volume`.
fn listen(over: &mut Table, last: &Last, kept: &str, now: &Value, volume: f64) {
    let (_, shown) = changed(Some(last), now, || shape(volume));
    let shown = shown.expect("written");
    draw(over, mold_over(Some(kept), shown.mold));
}

#[test]
fn an_edit_takes_the_lines_away_and_an_undo_gives_them_back() {
    for tag in CATALOGS.others.iter().map(|(tag, _)| *tag).chain(["en"]) {
        let p = panel(tag);
        machinability::text::with_language(tag, || {
            let kept = mold_of(&p.cells());
            let mut table = drawn(p.cells());
            let before = rows(&table);
            let last = p.record(&token("a", 1), shape(100.0)).expect("record");
            listen(&mut table, &last, &kept, &token("a", 2), 90.0);
            // Without the spaces: Japanese and Chinese have none where a row ends.
            let plain = |text: &str| text.replace(' ', "");
            assert_eq!(plain(&words(&table)), plain(t("status.stale")), "{tag}");
            for (_, text, indent) in rows(&table) {
                assert!(
                    plugin_panel::width::of(&text) <= room(indent),
                    "{tag}: {text}"
                );
            }
            listen(&mut table, &last, &kept, &token("a", 3), 100.0);
            assert_eq!(rows(&table), before, "{tag}");
        });
    }
}

/// An edit of the finished mold and its Undo: the tab says what the others say of the mold, not that the
/// check is out of date.
#[test]
fn on_the_finished_mold_the_tab_says_that_it_is_one() {
    let p = panel("en");
    let kept = mold_of(&p.cells());
    let mut table = drawn(p.cells());
    let last = p.record(&token("a", 1), shape(100.0)).expect("record");
    let last = last.with_made(shape(500.0), "Mold made.");
    for (revision, volume, says) in [
        (2, 500.0, t("mold.made.about")),
        (3, 510.0, t("status.stale")),
        (4, 500.0, t("mold.made.about")),
    ] {
        listen(&mut table, &last, &kept, &token("a", revision), volume);
        assert_eq!(words(&table), says, "r{revision}");
    }
    let before = rows(&drawn(p.cells()));
    listen(&mut table, &last, &kept, &token("a", 5), 100.0);
    assert_eq!(rows(&table), before, "back on the part");
}

/// The step into the workspace on another design clears the panel and draws the tab of a design without
/// a check: back on the checked one, no line of that tab stays, and each row has its own id and indent.
#[test]
fn back_from_a_design_without_a_check_the_tab_is_whole() {
    let mut p = panel("en");
    // Fewer rows than the tab before a check.
    p.mold.lines.truncate(2);
    p.mold.open = None;
    let kept = mold_of(&p.cells());
    let before = rows(&drawn(p.cells()));
    let last = p.record(&token("a", 1), shape(100.0)).expect("record");
    let first = first_cells(&mold_tab::first(), None);
    let mut table = drawn(first.clone());
    listen(&mut table, &last, &kept, &token("b", 7), 1.0);
    assert_eq!(words(&table), t("status.other_design"));
    let mut table = drawn(first);
    listen(&mut table, &last, &kept, &token("a", 1), 100.0);
    assert_eq!(rows(&table), before);
}

#[test]
fn a_panel_of_an_older_version_stays_as_it_is() {
    assert_eq!(mold_over(None, Some("x")), []);
    assert_eq!(mold_over(None, None), []);
    assert_eq!(mold_over(Some("not JSON"), None), []);
    // The rows are as wide as the panel, so the line is broken for a row without an indent.
    let tab = lines::Tab::default();
    let kept = mold_of(&lines::rows(mold_tab::BIND, &tab));
    let cells = mold_over(Some(&kept), Some(t("status.stale")));
    let text = |c: &Cell| matches!(c, Cell::Text(t) if plugin_panel::width::of(t) <= WIDTH);
    assert!(cells.iter().all(|(_, c)| text(c) || *c == Cell::Integer(0)));
}
