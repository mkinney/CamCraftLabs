//! The translated catalogs against the English one (CamCraftLabs#1107, the way of Make
//! Parametric's, CamCraftLabs#742): each has every id, with the same placeholders, code words,
//! numbers and unit words, names the buttons by their own labels, takes no more room than the
//! English in the places that limit it, uses the glossary's word for the shop terms, and says
//! whether a native speaker has reviewed it.
//! Provenance: our own tests.

use machinability_plugin::panel::{STATUS_ROWS, rows_of};
use moldability_plugin::text::{self, CATALOGS, NOTE};
use plugin_panel::rows::WIDTH;
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Each language but English.
fn translated() -> impl Iterator<Item = &'static str> {
    CATALOGS.iter().map(|(l, _)| *l).filter(|l| *l != "en")
}

/// Each (id, English text, text in `lang`); fails on an id that `lang` lacks, has extra, or
/// leaves empty.
fn pairs(lang: &str) -> Vec<(String, String, String)> {
    let own = text::catalog(lang);
    let mut out = Vec::new();
    let english = text::catalog("en");
    for (id, en) in english {
        let got = own.get(id).copied();
        let got = got.unwrap_or_else(|| panic!("{lang}.json: no text for {id}"));
        assert!(!got.trim().is_empty(), "{lang}.json: {id} has no text");
        out.push((id.to_string(), en.to_string(), got.to_string()));
    }
    let extra: Vec<&&str> = own
        .keys()
        .filter(|k| ***k != *NOTE && !english.contains_key(*k))
        .collect();
    assert!(
        extra.is_empty(),
        "{lang}.json: ids English does not have: {extra:?}"
    );
    out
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

#[test]
fn each_locale_file_is_a_catalog_and_reads() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("locales");
    let files: BTreeSet<String> = fs::read_dir(dir)
        .expect("locales")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().replace(".json", ""))
        .collect();
    let listed: BTreeSet<String> = CATALOGS.iter().map(|(l, _)| l.to_string()).collect();
    assert_eq!(files, listed);
    for (lang, json) in CATALOGS {
        let read: Value = serde_json::from_str(json).expect(lang);
        assert!(read.is_object(), "{lang}.json is not an object");
    }
}

/// Words of a control, a unit or a standard that no translation changes: a placeholder, a number,
/// a unit, a code or a G-code word stays as the English has it, for each id (CamCraftLabs#1107).
#[test]
fn each_translation_keeps_placeholders_code_words_numbers_and_units() {
    for lang in translated() {
        for (id, en, got) in pairs(lang) {
            assert_eq!(
                marked(&en, '{', '}'),
                marked(&got, '{', '}'),
                "{lang}.json: placeholders of {id}"
            );
            assert_eq!(
                marked(&en, '`', '`'),
                marked(&got, '`', '`'),
                "{lang}.json: code words of {id}"
            );
            assert_eq!(numbers(&en), numbers(&got), "{lang}.json: numbers of {id}");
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
            assert_eq!(count(&en), count(&got), "{lang}.json: {unit} in {id}");
        }
    }
}

/// Each catalog says whether a native speaker has reviewed it: `_note` says it has not, or
/// `_reviewed` names who has and when. A run that translates again does not overwrite a text a
/// native reader has reviewed (docs/decisions/1107-moldability-locales.md).
#[test]
fn each_translation_says_whether_a_native_reviewed_it() {
    assert!(!text::catalog("en").contains_key(NOTE));
    assert!(!text::catalog("en").contains_key("_reviewed"));
    for lang in translated() {
        let catalog = text::catalog(lang);
        let note = catalog.get(NOTE).copied();
        let reviewed = catalog.get("_reviewed").copied();
        assert!(
            note.is_some() ^ reviewed.is_some(),
            "{lang}.json: has both or neither of {NOTE} and _reviewed"
        );
        if let Some(note) = note {
            assert!(
                note.contains("Not reviewed by a native speaker"),
                "{lang}.json: {NOTE}"
            );
        }
        if let Some(who) = reviewed {
            assert!(who.len() > 8, "{lang}.json: _reviewed names no one");
        }
    }
}

/// The buttons of the panel: six of them share one toolbar, at most [`WIDTH`] characters each.
#[test]
fn button_labels_fit_the_toolbar() {
    for lang in translated() {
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
    for lang in translated() {
        let card = text::text_in(lang, "plugin.description");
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
    for lang in translated() {
        for (id, en, got) in pairs(lang) {
            if !id.starts_with("status.") {
                continue;
            }
            let most = rows_of(&filled(&en), 20).len().max(STATUS_ROWS);
            let rows = rows_of(&filled(&got), 20);
            assert!(
                rows.len() <= most,
                "{lang}.json: {id}: {} rows: {rows:?}",
                rows.len()
            );
        }
    }
}

/// A message that tells the person to press a button must name it as the button does.
#[test]
fn a_message_names_a_button_by_its_label() {
    let buttons = [
        "check",
        "export-report",
        "fix-corners",
        "fix-draft",
        "make-mold",
        "settings",
    ];
    for lang in translated() {
        for (id, en, got) in pairs(lang) {
            if !id.starts_with("status.")
                && !id.starts_with("error.")
                && !id.starts_with("failure.")
            {
                continue;
            }
            for button in buttons {
                let label = format!("button.{button}");
                let (en_label, own) = (text::text_in("en", &label), text::text_in(lang, &label));
                assert!(
                    !en.contains(&en_label) || got.contains(&own),
                    "{lang}.json: {id} does not say {own}"
                );
            }
        }
    }
}

/// The glossary's native words for `term` in `lang`, lower case, each without its ending (a plural
/// or a case changes it) in the scripts with upper and lower case.
fn glossary(lang: &str, term: &str) -> Vec<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/glossary");
    let mut out = Vec::new();
    for part in [
        "",
        "-books",
        "-books-2",
        "-solidcraft",
        "-products-agent",
        "-vendor-2",
    ] {
        let Ok(tsv) = fs::read_to_string(dir.join(format!("{lang}{part}.tsv"))) else {
            continue;
        };
        for line in tsv.lines().filter(|l| !l.starts_with('#')) {
            let cells: Vec<&str> = line.split('\t').collect();
            if cells.get(1) != Some(&term) {
                continue;
            }
            let word = cells.get(4).copied().unwrap_or_default().to_lowercase();
            let letters = word.chars().count();
            let cut = match letters {
                _ if !word.chars().any(char::is_lowercase) => 0,
                0..=3 => 0,
                4 => 1,
                _ => 2,
            };
            let stem: String = word.chars().take(letters - cut).collect();
            if !stem.is_empty() {
                out.push(stem);
            }
        }
    }
    out
}

/// The shop terms of the plugin whose sense is the same in every text that names them: a gate, a
/// draft, a wall's material… "edge" and "mold" are not here: "edge gate" names a gate, not an
/// edge, and "mold" names the command-line tool as often as the tool itself (docs/decisions/
/// 1107-moldability-locales.md).
const SHOP_TERMS: [&str; 16] = [
    "gate", "draft", "thread", "texture", "undercut", "rib", "ejector", "sprue", "runner", "part",
    "material", "tool", "boss", "face", "plane", "radius",
];

#[test]
fn the_shop_terms_are_the_glossarys() {
    for lang in translated() {
        for term in SHOP_TERMS {
            let words = glossary(lang, term);
            assert!(!words.is_empty(), "data/glossary has no {lang} for {term}");
            for (id, en, got) in pairs(lang) {
                // A placeholder keeps the English name of its value, so it names no term.
                let plain = |s: &str| -> String {
                    let mut out = String::new();
                    let mut rest = s;
                    while let Some((before, after)) = rest.split_once('{') {
                        out.push_str(before);
                        rest = match after.split_once('}') {
                            Some((_, tail)) => tail,
                            None => "",
                        };
                    }
                    out.push_str(rest);
                    out.to_lowercase()
                };
                let en = plain(&en);
                // An underscore joins a parameter name (`hinge_faces`), which names no term.
                let names_it = en
                    .split(|c: char| !c.is_alphabetic() && c != '_')
                    .any(|w| w.strip_suffix('s').unwrap_or(w) == term);
                let got = plain(&got);
                assert!(
                    !names_it || words.iter().any(|w| got.contains(w.as_str())),
                    "{lang}.json: {id} uses none of {words:?} for {term}"
                );
            }
        }
    }
}

#[test]
fn a_language_tag_finds_its_catalog() {
    let scan = |lang: &str| text::text_in(lang, "button.check");
    for (tag, label) in [
        ("de", "Neu prüfen"),
        ("DE", "Neu prüfen"),
        ("de-CH", "Neu prüfen"),
        ("de_AT", "Neu prüfen"),
        ("nl", "Opnieuw controleren"),
        ("NL", "Opnieuw controleren"),
        ("nl-BE", "Opnieuw controleren"),
        ("en", "Check again"),
        ("EN", "Check again"),
        // No catalog: English.
        ("fr", "Check again"),
        ("zh-TW", "Check again"),
        ("den", "Check again"),
        ("", "Check again"),
    ] {
        assert_eq!(scan(tag), label, "{tag:?}");
    }
    assert_eq!(
        text::t("button.check"),
        "Check again",
        "English until the API names a language"
    );
}
