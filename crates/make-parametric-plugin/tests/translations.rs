//! The translated catalogs against the English one (CamCraftLabs#742): each has every key, with
//! the same placeholders and the same code words, names the buttons by their own labels, uses the
//! glossary's word for the CAD terms, and says that no native speaker has reviewed it. A key that
//! only a translation has is not an error: it shows nowhere, and a mistyped key is found as the
//! missing one.

#[path = "../../../build-support/review.rs"]
mod review;

use make_parametric_plugin::text::{self, CATALOGS, NOTE};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Each language but English.
fn translated() -> impl Iterator<Item = &'static str> {
    CATALOGS.iter().map(|(l, _)| *l).filter(|l| *l != "en")
}

/// Each (key, English text, text in `lang`); fails on a key that `lang` lacks or leaves empty.
fn pairs(lang: &str) -> Vec<(String, String, String)> {
    let own = text::catalog(lang);
    let pair = |(key, en): (&String, &serde_json::Value)| {
        let got = own.get(key).and_then(|v| v.as_str()).unwrap_or_default();
        assert!(!got.trim().is_empty(), "{lang}.json: no text for {key}");
        let en = en.as_str().expect("en.json holds strings").to_string();
        (key.clone(), en, got.to_string())
    };
    text::catalog("en").iter().map(pair).collect()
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
        let read: serde_json::Value = serde_json::from_str(json).expect(lang);
        assert!(read.is_object(), "{lang}.json is not an object");
    }
}

#[test]
fn each_translation_has_every_key_with_its_placeholders_and_code_words() {
    for lang in translated() {
        for (key, en, got) in pairs(lang) {
            assert_eq!(
                marked(&en, '{', '}'),
                marked(&got, '{', '}'),
                "{lang}.json: placeholders of {key}"
            );
            assert_eq!(
                marked(&en, '`', '`'),
                marked(&got, '`', '`'),
                "{lang}.json: code words of {key}"
            );
            for product in ["Make Parametric", "SolidCraft"] {
                assert_eq!(
                    en.matches(product).count(),
                    got.matches(product).count(),
                    "{lang}.json: {product} in {key}"
                );
            }
        }
    }
}

/// The Workshop card takes a summary of at most 160 characters. Read from the translations only:
/// the English one comes with the Workshop listing.
#[test]
fn each_workshop_summary_fits_the_card() {
    for lang in translated() {
        let summary = text::text_in(lang, "workshop.summary");
        assert!(summary.chars().count() <= 160, "{lang}.json: {summary}");
    }
}

#[test]
fn each_translation_says_whether_a_native_speaker_reviewed_it() {
    assert!(!text::catalog("en").contains_key(NOTE));
    for lang in translated() {
        // CamCraftLabs#1633: the note has a word on the review, one of the two words of
        // build-support/review.rs.
        let Some(note) = text::catalog(lang).get(NOTE).and_then(|v| v.as_str()) else {
            panic!("{lang}.json has no {NOTE}");
        };
        if let Err(why) = review::reviewed(note) {
            panic!("{lang}.json: {NOTE}: {why}");
        }
    }
}

/// A message that tells the person to press a button must name it as the button does.
#[test]
fn a_message_names_a_button_by_its_label() {
    for lang in translated() {
        for (key, en, got) in pairs(lang) {
            if !key.starts_with("status.") && !key.starts_with("error.") {
                continue;
            }
            for button in ["scan", "apply", "rename"] {
                let label = format!("panel.button.{button}");
                let (en_label, own) = (text::text_in("en", &label), text::text_in(lang, &label));
                assert!(
                    !en.contains(&en_label) || got.contains(&own),
                    "{lang}.json: {key} does not say {own}"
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
    for part in ["", "-books", "-books-2", "-solidcraft"] {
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

/// The terms that data/glossary has no word for yet. Once it has one, the test below asks for it.
const NO_WORD_YET: [(&str, &str); 10] = [
    ("da", "feature"),
    ("hi", "dimension"),
    ("hi", "feature"),
    ("hi", "plane"),
    ("hi", "sketch"),
    ("hi", "thread"),
    ("pl", "dimension"),
    ("pl", "feature"),
    ("pl", "sketch"),
    ("pl", "thread"),
];

#[test]
fn the_cad_terms_are_the_glossarys() {
    for lang in translated() {
        for term in ["feature", "sketch", "dimension", "plane", "thread"] {
            let words = glossary(lang, term);
            if words.is_empty() && NO_WORD_YET.contains(&(lang, term)) {
                continue;
            }
            assert!(!words.is_empty(), "data/glossary has no {lang} for {term}");
            for (key, en, got) in pairs(lang) {
                let en = en.to_lowercase();
                let names_it = en
                    .split(|c: char| !c.is_alphabetic())
                    .any(|w| w.strip_suffix('s').unwrap_or(w) == term);
                let got = got.to_lowercase();
                assert!(
                    !names_it || words.iter().any(|w| got.contains(w.as_str())),
                    "{lang}.json: {key} uses none of {words:?} for {term}"
                );
            }
        }
    }
}

#[test]
fn a_language_tag_finds_its_catalog() {
    let scan = |lang: &str| text::text_in(lang, "panel.button.scan");
    for (tag, label) in [
        ("de", "Suchen"),
        ("de-AT", "Suchen"),
        ("fr_CA", "Analyser"),
        ("ES", "Analizar"),
        ("zh", "扫描"),
        ("zh-cn", "扫描"),
        ("zh-Hans-HK", "扫描"),
        ("nb-NO", "Søk"),
        ("nn", "Søk"),
        ("pt-BR", "Analisar"),
        ("ru", "Сканировать"),
        ("hi-IN", "स्कैन करें"),
        // No catalog: English, also for Traditional Chinese.
        ("el", "Scan"),
        ("zh-TW", "Scan"),
        ("zh-Hant", "Scan"),
        ("den", "Scan"),
        ("", "Scan"),
    ] {
        assert_eq!(scan(tag), label, "{tag:?}");
    }
    assert_eq!(
        text::t("panel.button.scan"),
        "Scan",
        "English until the API names a language"
    );
}
