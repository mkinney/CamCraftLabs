//! Nothing in the panel loses its end at 250 points (CamCraftLabs#1498), as in the machinability plugin's
//! test of the same name: the longest line of each text is held against the width of the panel that
//! SolidCraft v0.75.0 gives a plugin's workspace. And before the first check each tab says what to do.
//! Provenance: our own measure of SolidCraft v0.75.0's panel, whose cards are 218 points wide.

use machinability::text::with_language;
use moldability_plugin::kept::{Kept, failed_cells, first_cells};
use moldability_plugin::layout::LAYOUT;
use moldability_plugin::text::{CATALOGS, LANGUAGES, t, tf};
use moldability_plugin::{mold_tab, options};
use plugin_panel::{Cell, WIDTH, Widget, width};
use serde_json::json;

mod table;
use table::table;

/// Tenths of a point: the room of a row of buttons, the edges of one, the gap after it, a letter.
const ROW: usize = 2180;
const EDGES: usize = 200;
const GAP: usize = 80;
const LETTER: usize = 65;

/// Every text cell of the panel but the row ids fits.
fn whole(cells: &[(String, Cell)], what: &str) {
    let mut seen = 0;
    for (path, cell) in cells {
        if let Cell::Text(t) = cell
            && !path.ends_with("/id")
        {
            assert!(width::of(t) <= WIDTH, "{what}: {path}: {t}");
            seen += 1;
        }
    }
    assert!(seen > 5, "{what}: {seen} texts");
}

fn panel(name: &str) -> Kept {
    let path = format!(
        "{}/../../data/mold/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let step = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let s = options::settings(&json!({})).expect("settings");
    let bodies = ["Body1".to_string()];
    let checked = moldability_plugin::check(&step, &s, &bodies, &[]);
    let mut p = checked.expect("check").panel;
    let missing = mold_tab::missing(&s, options::machine(&json!({})), None, 1, 0);
    p.mold = mold_tab::tab(&s.process, missing, None);
    p
}

/// The panel after a check, at each step, with every line open.
#[test]
fn every_line_of_a_checked_part_fits() {
    for name in ["clean", "draft", "wall", "boss"] {
        let mut p = panel(name);
        whole(&p.cells(), name);
        for at in 0..p.steps.list.len() {
            p.steps.at = at;
            whole(&p.cells(), &format!("{name} step {at}"));
        }
        p.all = true;
        whole(&p.cells(), &format!("{name} all"));
        for k in 0..p.mold.lines.len() {
            p.mold.open = Some(k);
            whole(&p.cells(), &format!("{name} mold {k}"));
        }
    }
}

/// The answers and the counts are one row each, so that the tabs under them never move.
#[test]
fn the_answers_take_one_row_in_every_language() {
    let others = CATALOGS.others.iter().map(|(tag, _)| *tag);
    for tag in std::iter::once("en").chain(others) {
        with_language(tag, || {
            whole(&first_cells(&mold_tab::first(), None), tag);
            whole(&failed_cells(t("panel.first"), t("panel.first")), tag);
            for id in [
                "step.answer.costly",
                "step.answer.none",
                "step.answer.not_yet",
                "step.answer.open",
                "step.answer.ready",
                "step.count.none",
                "step.count.open",
            ] {
                assert!(width::of(t(id)) <= WIDTH, "{tag} {id}: {}", t(id));
            }
            let most = tf("step.count", &[("fix", &12), ("consider", &12)]);
            assert!(width::of(&most) <= WIDTH, "{tag}: {most}");
        });
    }
}

/// No button, tab or table header is outside the panel in English, the language that SolidCraft shows a
/// plugin in.
#[test]
fn the_buttons_the_tabs_and_the_headers_fit() {
    let row = |labels: &[&'static str]| -> usize {
        let one = |id: &&'static str| EDGES + LETTER * width::of(t(id));
        labels.iter().map(one).sum::<usize>() + GAP * labels.len().saturating_sub(1)
    };
    let mut rows = 0;
    for w in &LAYOUT {
        match w {
            Widget::Toolbar(b) | Widget::Switched(b) => {
                let labels: Vec<&'static str> = b.iter().map(|(_, l)| *l).collect();
                let shown: Vec<&str> = labels.iter().map(|l| t(l)).collect();
                assert!(row(&labels) <= ROW, "{}: {shown:?}", row(&labels));
                rows += 1;
            }
            // SolidCraft gives each tab the same width.
            Widget::Tabs(tabs) => {
                for (label, _) in *tabs {
                    let wide = LETTER * width::of(t(label));
                    assert!(wide + GAP <= ROW / tabs.len(), "{}", t(label));
                }
            }
            Widget::Table { label, .. } => {
                assert!(width::of(t(label)) <= WIDTH, "{}", t(label));
            }
            Widget::Group(_) | Widget::List { .. } => {}
        }
    }
    assert!(rows >= 5, "{rows}");
}

/// Before the first check: what to press stands at the top, in the status under the buttons and in
/// the table of each tab, and only buttons that work are on (tests/on.rs).
#[test]
fn before_the_first_check_each_tab_says_what_to_do() {
    let cells = first_cells(&mold_tab::first(), None);
    let text = |bind: &str| -> String {
        let rows = table(&cells, bind);
        let all: Vec<&str> = rows.values().map(|(_, t)| t.as_str()).collect();
        all.join(" ").trim().to_string()
    };
    assert_eq!(text("summary"), "Not checked yet Press Check part first");
    for bind in ["status", "step", "findings", "mold"] {
        assert!(
            text(bind).to_lowercase().contains("press check part"),
            "{bind}: {}",
            text(bind)
        );
    }
}

/// The names of the buttons and the tabs in every language that the Settings offer (CamCraftLabs#1504).
/// SolidCraft shows the English ones, as plugin.json has them; the others wait until it takes them.
#[test]
fn the_names_of_the_buttons_and_tabs_fit_in_every_language() {
    let mut ids = Vec::new();
    for w in &LAYOUT {
        match w {
            Widget::Toolbar(b) | Widget::Switched(b) => ids.extend(b.iter().map(|(_, l)| *l)),
            Widget::Tabs(tabs) => ids.extend(tabs.iter().map(|(l, _)| *l)),
            Widget::Group(_) | Widget::Table { .. } | Widget::List { .. } => {}
        }
    }
    assert!(ids.len() > 10, "only {} labels found", ids.len());
    for tag in std::iter::once("en").chain(LANGUAGES.iter().map(|(tag, _)| *tag)) {
        for id in &ids {
            let label = CATALOGS.text(tag, id);
            assert!(width::of(label) <= WIDTH, "{tag} {id}: {label}");
        }
    }
}
