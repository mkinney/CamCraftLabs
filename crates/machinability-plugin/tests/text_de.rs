//! The German catalog (locales/de/; CamCraftLabs#711): every English text has a German one, and
//! each German text keeps the limits of the place that shows it, the words a user types and the
//! names of the plugin's own buttons.
//! Provenance: our own tests.

use machinability_plugin::panel::{STATUS_ROWS, WIDTH, wrap};
use machinability_plugin::text::CATALOGS;
use plugin_panel::text::placeholders;

fn german() -> &'static [(&'static str, &'static str)] {
    CATALOGS
        .languages()
        .find(|(tag, _)| *tag == "de")
        .map(|(_, entries)| entries)
        .expect("a German catalog")
}

/// `text` with every placeholder replaced by a short value.
fn filled(text: &str) -> String {
    placeholders(text).iter().fold(text.to_string(), |t, name| {
        t.replace(&format!("{{{name}}}"), "x")
    })
}

/// The parts of `text` between `open` and `close`.
fn quoted(text: &str, open: char, close: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some((_, after)) = rest.split_once(open) {
        let Some((inside, tail)) = after.split_once(close) else {
            break;
        };
        out.push(inside.to_string());
        rest = tail;
    }
    out
}

#[test]
fn german_has_every_english_text_and_no_other() {
    let en: Vec<&str> = CATALOGS.english.iter().map(|(id, _)| *id).collect();
    let de: Vec<&str> = german().iter().map(|(id, _)| *id).collect();
    assert_eq!(de, en);
    for (id, text) in german() {
        assert!(!text.trim().is_empty(), "de: `{id}` has no text");
    }
    assert!(CATALOGS.problems().is_empty(), "{:?}", CATALOGS.problems());
}

#[test]
fn a_german_tag_finds_the_german_catalog() {
    for tag in ["de", "DE", "de-CH", "de_AT"] {
        assert_eq!(CATALOGS.text(tag, "button.rate"), "Teil prüfen", "{tag}");
    }
    assert_eq!(CATALOGS.text("en", "button.rate"), "Check part");
}

/// The limits that tests/install_dialog.rs and tests/manifest.rs hold the English texts to.
#[test]
fn german_texts_fit_where_they_are_shown() {
    for (id, text) in german() {
        if id.starts_with("entry.") && id.ends_with(".title") {
            assert!(text.len() <= 80, "{id}: {} bytes", text.len());
        }
        if id.starts_with("entry.") && id.ends_with(".text") {
            assert!(text.len() <= 160, "{id}: {} bytes", text.len());
            assert!(text.ends_with('.') && !text.contains('\n'), "{id}");
        }
        if id.starts_with("ribbon.") {
            assert!(!text.contains('-') && text.len() <= 80, "{id}");
        }
        if id.starts_with("button.") {
            assert!(text.chars().count() <= WIDTH, "{id}");
        }
    }
    let card = CATALOGS.text("de", "plugin.description");
    assert!(card.chars().count() <= 240, "{}", card.chars().count());
    assert!(!card.chars().any(char::is_control));
}

/// A German status takes no more rows than the English one, or than the status has.
#[test]
fn german_status_lines_take_no_more_rows_than_english() {
    for (id, text) in german().iter().filter(|(id, _)| id.starts_with("status.")) {
        let en = CATALOGS.text("en", id);
        let most = wrap(&filled(en), WIDTH).len().max(STATUS_ROWS);
        let rows = wrap(&filled(text), WIDTH);
        assert!(rows.len() <= most, "{id}: {} rows: {rows:?}", rows.len());
    }
}

/// Words in backticks are what a user or a script types, so they stay. Straight quotes hold a
/// typed word too (`remove "all"`) or a name the user reads: a German text keeps the first and
/// may give the second „in German quotes“, but invents no typed word.
#[test]
fn german_keeps_the_words_a_user_types() {
    for (id, text) in german() {
        let en = CATALOGS.text("en", id);
        assert_eq!(quoted(text, '`', '`'), quoted(en, '`', '`'), "{id}: {text}");
        let (typed, shown) = (quoted(text, '"', '"'), quoted(text, '„', '“'));
        let english = quoted(en, '"', '"');
        assert!(typed.iter().all(|w| english.contains(w)), "{id}: {text}");
        assert!(typed.len() + shown.len() >= english.len(), "{id}: {text}");
    }
}

/// A name in „German quotes“ is the name a button, a ribbon label, a command or a choice of the
/// plugin shows: the labels of the panel are the English ones of `plugin.json`, in every language
/// (CamCraftLabs#1533), and the choices are German.
#[test]
fn german_names_its_own_buttons_as_they_are_shown() {
    let names: Vec<String> = german()
        .iter()
        .filter(|(id, _)| {
            id.starts_with("button.")
                || id.starts_with("ribbon.")
                || (id.starts_with("entry.") && id.ends_with(".title"))
                || id.starts_with("panel.tab.")
        })
        .map(|(id, _)| CATALOGS.text("en", id).to_string())
        .collect();
    let choices: Vec<&str> = german()
        .iter()
        .filter(|(id, _)| id.starts_with("choice."))
        .map(|(_, text)| *text)
        .collect();
    let mut seen = 0;
    for (id, text) in german() {
        for name in quoted(text, '„', '“').iter().filter(|n| !n.contains('{')) {
            seen += 1;
            assert!(
                names.contains(name) || choices.iter().any(|c| c.contains(name.as_str())),
                "{id}: „{name}“ is no button, command or choice"
            );
        }
    }
    assert!(seen > 20, "only {seen} names");
}
