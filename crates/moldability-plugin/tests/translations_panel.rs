//! The translated texts of the plugin where the panel sets a limit (CamCraftLabs#1107): the same
//! product names and code words, buttons that fit and are named by their labels, a description that
//! fits the card, and status lines no longer than the English. tests/translations.rs has the checks
//! that hold for the mold crate's texts too. Provenance: our own tests.

use machinability_plugin::panel::{STATUS_ROWS, wrap};
use moldability_plugin::text::{CATALOGS, LANGUAGES, t};
use plugin_panel::rows::WIDTH;
use std::collections::BTreeSet;

/// Each (id, English text, text in `lang`).
fn pairs(lang: &str) -> Vec<(&'static str, &'static str, &'static str)> {
    let own = CATALOGS.english.iter();
    own.map(|(id, en)| (*id, *en, CATALOGS.text(lang, id)))
        .collect()
}

/// The parts of `s` between `open` and `close`, as a set.
fn marked(s: &str, open: char, close: char) -> BTreeSet<&str> {
    let mut out = BTreeSet::new();
    let mut rest = s;
    while let Some((_, after)) = rest.split_once(open) {
        let Some((inside, tail)) = after.split_once(close) else {
            panic!("{open} without {close} in {s:?}");
        };
        out.insert(inside);
        rest = tail;
    }
    out
}

/// The number runs of `s`, in order: digits, with a dot between two digits.
fn numbers(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut word = String::new();
    for c in s.chars() {
        if c.is_ascii_digit()
            || (c == '.' && word.chars().last().is_some_and(|l| l.is_ascii_digit()))
        {
            word.push(c);
        } else if !word.is_empty() {
            out.push(word.clone());
            word.clear();
        }
    }
    if !word.is_empty() {
        out.push(word);
    }
    out
}

/// Words of a control, a unit or a standard that no translation changes: a placeholder, a number,
/// a unit, a code or a G-code word stays as the English has it, for each id (CamCraftLabs#1107).
#[test]
fn each_translation_keeps_placeholders_code_words_numbers_and_units() {
    for (lang, _) in LANGUAGES {
        for (id, en, got) in pairs(lang) {
            assert_eq!(
                marked(en, '{', '}'),
                marked(got, '{', '}'),
                "{lang}.json: placeholders of {id}"
            );
            assert_eq!(
                marked(en, '`', '`'),
                marked(got, '`', '`'),
                "{lang}.json: code words of {id}"
            );
            assert_eq!(numbers(en), numbers(got), "{lang}.json: numbers of {id}");
            for product in [
                "Moldability",
                "SolidCraft",
                "STEP",
                "MiB",
                "Shore A",
                "HDPE",
                "LDPE",
            ] {
                assert_eq!(
                    en.matches(product).count(),
                    got.matches(product).count(),
                    "{lang}.json: {product} in {id}"
                );
            }
            let unit = "mm";
            let count = |s: &str| {
                s.split(|c: char| !c.is_ascii_alphanumeric())
                    .filter(|w| *w == unit)
                    .count()
            };
            assert_eq!(count(en), count(got), "{lang}.json: {unit} in {id}");
        }
    }
}

/// The buttons of the panel: at most [`WIDTH`] characters each.
#[test]
fn button_labels_fit_the_toolbar() {
    for (lang, _) in LANGUAGES {
        for (id, _, got) in pairs(lang) {
            if id.starts_with("button.") {
                assert!(
                    got.chars().count() <= WIDTH,
                    "{lang}.json: {id}: {} characters",
                    got.chars().count()
                );
            }
        }
    }
}

/// The install dialog and the plugin's card: at most 240 characters.
#[test]
fn the_plugin_description_fits_the_card() {
    for (lang, _) in LANGUAGES {
        let card = CATALOGS.text(lang, "plugin.description");
        assert!(card.chars().count() <= 240, "{lang}.json: {card}");
        assert!(!card.chars().any(char::is_control));
    }
}

/// A status takes no more rows than the English one, or than the status has.
#[test]
fn status_lines_take_no_more_rows_than_english() {
    let filled = |text: &str| {
        plugin_panel::text::placeholders(text)
            .iter()
            .fold(text.to_string(), |t, name| {
                t.replace(&format!("{{{name}}}"), "x")
            })
    };
    for (lang, _) in LANGUAGES {
        for (id, en, got) in pairs(lang) {
            if !id.starts_with("status.") {
                continue;
            }
            let most = wrap(&filled(en), WIDTH).len().max(STATUS_ROWS);
            let rows = wrap(&filled(got), WIDTH);
            assert!(
                rows.len() <= most,
                "{lang}.json: {id}: {} rows: {rows:?}",
                rows.len()
            );
        }
    }
}

/// A text that sends the person to a tab must name it as the tab does: the tabs of `plugin.json`
/// are the English labels in every language (CamCraftLabs#1533).
#[test]
fn a_tab_is_named_as_its_label() {
    let tabs = [
        ("tab Fix", "panel.tab.fix"),
        ("tab All", "panel.tab.all"),
        ("tab Mold", "panel.tab.mold"),
        ("tab Pour", "panel.tab.pour"),
        ("tab Make mold", "button.make-mold"),
    ];
    let mut wrong = Vec::new();
    for (tag, _) in CATALOGS.others {
        for (id, english) in CATALOGS.english {
            for (name, label) in tabs {
                let label = CATALOGS.text("en", label);
                if english.contains(name) && !CATALOGS.text(tag, id).contains(label) {
                    wrong.push(format!("{tag}: {id} does not name the tab {label}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A message that tells the person to press a button must name it as the button does: the labels
/// of `plugin.json` are the English ones in every language, because SolidCraft 0.75.0 refuses a
/// `ui-provider.describe` that differs from them (CamCraftLabs#1514, #1533).
#[test]
fn a_message_names_a_button_by_its_label() {
    let buttons = [
        "button.check",
        "button.export-report",
        "button.fix-corners",
        "button.fix-draft",
        "button.make-mold",
        "button.settings",
        "button.step-fix",
    ];
    for (lang, _) in LANGUAGES {
        for (id, en, got) in pairs(lang) {
            // A label of the panel itself is not a text that names another button. `page.settings`
            // is the heading over the settings table of the saved report: it has the word of the
            // button Settings and names no button, so it is translated (tests/shown_labels.rs).
            if id == "page.settings"
                || id.starts_with("button.")
                || id.starts_with("ribbon.")
                || (id.starts_with("entry.") && id.ends_with(".title"))
            {
                continue;
            }
            for label in buttons {
                let en_label = CATALOGS.text("en", label);
                assert!(
                    !en.contains(en_label) || got.contains(en_label),
                    "{lang}.json: {id} does not say {en_label}"
                );
            }
        }
    }
}

#[test]
fn a_language_tag_finds_its_catalog() {
    let scan = |lang: &str| CATALOGS.text(lang, "button.check");
    for (tag, label) in [
        ("de", "Teil prüfen"),
        ("DE", "Teil prüfen"),
        ("de-CH", "Teil prüfen"),
        ("de_AT", "Teil prüfen"),
        ("nl", "Onderdeel controleren"),
        ("NL", "Onderdeel controleren"),
        ("nl-BE", "Onderdeel controleren"),
        ("en", "Check part"),
        ("EN", "Check part"),
        ("fr", "Vérifier la pièce"),
        ("es-MX", "Revisar pieza"),
        ("sv", "Kontrollera detalj"),
        ("ro", "Verifică piesa"),
        ("ja", "部品をチェック"),
        ("zh-CN", "检查零件"),
        ("it", "Controlla pezzo"),
        ("hu", "Alkatrész ellenőrzése"),
        ("pt", "Verificar peça"),
        // Brazilian Portuguese serves both tags until Portugal has a catalog.
        ("pt-BR", "Verificar peça"),
        ("pt-PT", "Verificar peça"),
        ("tr", "Parçayı kontrol et"),
        ("no", "Kontroller del"),
        // The tags of the system for Bokmål and Nynorsk.
        ("nb-NO", "Kontroller del"),
        ("nn", "Kontroller del"),
        ("fi", "Tarkista osa"),
        ("fi-FI", "Tarkista osa"),
        ("uk", "Перевірити деталь"),
        ("uk-UA", "Перевірити деталь"),
        ("da", "Kontrollér delen"),
        ("da-DK", "Kontrollér delen"),
        ("bg", "Проверка на детайла"),
        ("bg-BG", "Проверка на детайла"),
        ("hi", "पार्ट जाँचें"),
        ("hi-IN", "पार्ट जाँचें"),
        // No catalog: English.
        ("ar", "Check part"),
        ("zh-TW", "Check part"),
        ("den", "Check part"),
        ("", "Check part"),
    ] {
        assert_eq!(scan(tag), label, "{tag:?}");
    }
    assert_eq!(
        t("button.check"),
        "Check part",
        "English until the API names a language"
    );
}
