//! Nothing in the panel loses its end at 250 points (CamCraftLabs#1498): SolidCraft v0.75.0 gives the
//! panel of a plugin's workspace that width, cuts a table cell at its edge and draws a button that does
//! not fit outside the panel. The longest line of each text is held against the width.
//! Provenance: our own measure of SolidCraft v0.75.0's panel, whose cards are 218 points wide.

use machinability::Settings;
use machinability::text::with_language;
use machinability_plugin::list::Saved;
use machinability_plugin::report::{Cell, LAYOUT, Widget, first, screen};
use machinability_plugin::text::{CATALOGS, LANGUAGES, NOT_IN_PANEL, language_field, t, tf};
use plugin_panel::{WIDTH, width};

/// Tenths of a point: the room of a row of buttons, the edges of one, the gap after it, a letter.
const ROW: usize = 2180;
const EDGES: usize = 200;
const GAP: usize = 80;
const LETTER: usize = 65;

fn languages() -> impl Iterator<Item = &'static str> {
    let others = CATALOGS.others.iter().map(|(tag, _)| *tag);
    std::iter::once("en").chain(others)
}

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

fn saved(name: &str, bodies: usize) -> Saved {
    let path = format!(
        "{}/../../data/machinability/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let names: Vec<String> = (1..=bodies).map(|n| format!("Body{n}")).collect();
    let rated = machinability_plugin::rate(&text, &Settings::default(), &names, &[]);
    Saved::new(rated.expect("rated").model, t("status.rated"))
}

/// The panel after a check, at each step, and after a click on each kind of line.
#[test]
fn every_line_of_a_checked_part_fits() {
    for (name, bodies) in [
        ("solidcraft/clean", 1),
        ("solidcraft/machinability_demo", 1),
        ("solidcraft/machinability_demo", 2),
        ("solidcraft/deep_hole", 1),
        ("solidcraft/thin_wall", 1),
    ] {
        let mut s = saved(name, bodies);
        whole(&screen(&s), name);
        let steps = s.model.steps.as_ref().map_or(0, |x| x.list.len());
        for at in 0..steps {
            s.model.steps.as_mut().expect("steps").at = at;
            whole(&screen(&s), &format!("{name} step {at}"));
        }
        s.view.all = true;
        let rules = s.model.rules.clone();
        for rule in &rules {
            let problem = &rule.problems[0];
            for row in [&rule.id, &problem.id, &problem.places[0].id] {
                s.chosen = Some(row.clone());
                whole(&screen(&s), &format!("{name} row {row}"));
            }
        }
    }
}

/// The answers and the counts are one row each, so that the tabs under them never move.
#[test]
fn the_answers_take_one_row_in_every_language() {
    for tag in languages() {
        with_language(tag, || {
            whole(&first(t("panel.first")), tag);
            for id in [
                "step.answer.costly",
                "step.answer.failed",
                "step.answer.none",
                "step.answer.not_yet",
                "step.answer.open",
                "step.answer.ready",
                "step.count.none",
                "step.count.open",
                "step.press",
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

/// [`LANGUAGES`] and [`NOT_IN_PANEL`] are the languages of `locales/` and of the machinability crate's
/// catalogs, so no language is offered without its texts (CamCraftLabs#1106, #1504).
#[test]
fn the_languages_are_the_catalogs() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("locales");
    let mut folders: Vec<String> = std::fs::read_dir(dir)
        .expect("locales")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_ascii_lowercase())
        .collect();
    folders.sort();
    let offered = LANGUAGES.iter().map(|(tag, _)| *tag);
    let mut own: Vec<&str> = offered.chain(NOT_IN_PANEL.iter().copied()).collect();
    own.sort_unstable();
    assert_eq!(own, folders);
    let others = machinability::text::CATALOGS.others.iter();
    let of_findings: Vec<&str> = others.map(|(tag, _)| *tag).collect();
    assert_eq!(own, of_findings);
}

/// SolidCraft draws the words of a plugin's text from left to right, so the Settings offer no language
/// that is written from right to left, and a saved one gives an English panel (CamCraftLabs#1106).
#[test]
fn the_settings_offer_no_right_to_left_language() {
    let field = language_field();
    let choices = field["oneOf"].as_array().expect("choices");
    assert_eq!(choices.len(), LANGUAGES.len() + 1);
    for choice in choices {
        let tag = choice["const"].as_str().expect("a tag");
        assert!(!findings::bidi::is_rtl(tag), "{tag}");
    }
    for tag in NOT_IN_PANEL {
        assert!(findings::bidi::is_rtl(tag), "{tag}");
        let saved = serde_json::json!({ "language": tag });
        let shown = machinability_plugin::language::language_of(&saved);
        assert_eq!(shown, Some("en"), "{tag}");
    }
}
