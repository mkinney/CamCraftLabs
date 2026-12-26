//! The translated catalogs of Moldability (CamCraftLabs#1107) against the English texts: each has
//! every text and no other, made from the English of today, with the same placeholders, numbers,
//! units and codes, says that no native speaker has reviewed it, and uses the glossary's word for
//! the shop terms of the plugin's own texts. tests/translations_panel.rs has what the panel needs.
//! Provenance: our own tests.

mod all_texts;
mod marks;
mod shop_words;

use marks::marks;
use moldability_plugin::text::{CATALOGS, LANGUAGES};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn folder(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(name)
        .join("locales")
}

/// The file locales/<tag>.json of a crate.
fn file(name: &str, tag: &str) -> BTreeMap<String, Value> {
    let path = folder(name).join(format!("{tag}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path:?}: {e}"))
}

/// Fails with every line of `wrong`.
fn assert_none(wrong: Vec<String>) {
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// Calls `f(crate/tag, id, English, entry)` for each translated text that English has too.
fn each(mut f: impl FnMut(&str, &str, &str, &Value)) {
    for (name, english) in all_texts::all() {
        for (tag, _) in LANGUAGES {
            let own = file(name, tag);
            for (id, en) in &english {
                if let Some(entry) = own.get(id) {
                    f(&format!("{name}/{tag}"), id, en, entry);
                }
            }
        }
    }
}

#[test]
fn the_crates_have_the_same_languages_and_the_first_two_are_there() {
    let tags: BTreeSet<&str> = LANGUAGES.iter().map(|(tag, _)| *tag).collect();
    assert!(tags.contains("de") && tags.contains("nl"), "{tags:?}");
    for (name, _) in all_texts::all() {
        let files: BTreeSet<String> = std::fs::read_dir(folder(name))
            .expect("locales")
            .map(|e| {
                e.expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .replace(".json", "")
            })
            .filter(|tag| tag != "en")
            .collect();
        assert_eq!(
            files.iter().map(String::as_str).collect::<BTreeSet<_>>(),
            tags,
            "{name}"
        );
    }
    assert_eq!(LANGUAGES, mold::catalog::LANGUAGES);
    // A mold report also shows texts of the machinability crate, which sets the language: without
    // its catalog a language would stay English.
    for tag in tags {
        let own = machinability::text::CATALOGS.tag(tag);
        assert_eq!(own, tag.to_ascii_lowercase(), "machinability");
    }
}

#[test]
fn each_language_has_every_text_and_no_other() {
    let mut wrong = Vec::new();
    for (name, english) in all_texts::all() {
        for (tag, _) in LANGUAGES {
            let own = file(name, tag);
            let missing = english.keys().filter(|id| !own.contains_key(*id));
            wrong.extend(missing.map(|id| format!("{name}/{tag}: no text for {id}")));
            let extra = own.keys().filter(|id| {
                !id.starts_with('_') && !english.contains_key(*id) && !counted_form(name, id)
            });
            wrong.extend(extra.map(|id| format!("{name}/{tag}: {id} is not an English id")));
        }
    }
    assert_none(wrong);
}

#[test]
fn each_text_was_made_from_the_english_of_today() {
    let mut wrong = Vec::new();
    each(|at, id, en, entry| {
        if entry["from"] != findings::catalog::text_key(en) {
            wrong.push(format!("{at}: {id}: the English is now {en:?}"));
        }
    });
    assert_none(wrong);
}

/// The texts that count of one crate, each as `(one, few, many, other)` (CamCraftLabs#1107).
fn counted(
    crate_name: &str,
) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
    match crate_name {
        "mold" => mold::catalog::COUNTED,
        "moldability-plugin" => moldability_plugin::text::COUNTED,
        _ => &[],
    }
}

/// True when `id` is a `x.few` or `x.many` form of a counted pair of the crate (CamCraftLabs#1107).
fn counted_form(crate_name: &str, id: &str) -> bool {
    let Some(base) = id.strip_suffix(".few").or_else(|| id.strip_suffix(".many")) else {
        return false;
    };
    counted(crate_name)
        .iter()
        .any(|row| row.0.strip_suffix(".one") == Some(base))
}

/// A language whose counts need them has the few and many of every counted pair, read against the
/// pair's other text, made from its English of today, with its marks (CamCraftLabs#1107).
#[test]
fn a_forms_language_has_the_few_and_many_of_every_counted_pair() {
    let mut wrong = Vec::new();
    for (name, english) in all_texts::all() {
        for (tag, _) in LANGUAGES {
            if !findings::plural::has_forms(tag) {
                continue;
            }
            let own = file(name, tag);
            for row in counted(name) {
                let (_, few, many, other) = *row;
                let Some(en) = english.get(other) else {
                    wrong.push(format!("{name}/{tag}: {other} is not an English id"));
                    continue;
                };
                for id in [few, many] {
                    let Some(entry) = own.get(id) else {
                        wrong.push(format!("{name}/{tag}: no text for {id}"));
                        continue;
                    };
                    let text = entry["text"].as_str().unwrap_or_default();
                    if entry["from"] != findings::catalog::text_key(en) {
                        wrong.push(format!("{name}/{tag}: {id}: the English is now {en:?}"));
                    }
                    let (want, have) = (marks("en", en), marks(tag, text));
                    if want != have {
                        wrong.push(format!(
                            "{name}/{tag}: {id}\n  en: {en}\n  is: {text}\n  {want:?}\n  {have:?}"
                        ));
                    }
                    if ends(text) != ends(en) || text.trim().is_empty() {
                        wrong.push(format!("{name}/{tag}: {id}: empty, or not the spaces of the English at its ends"));
                    }
                }
            }
        }
    }
    assert_none(wrong);
}

/// The white space at both ends of a text: it joins the text to the next one.
fn ends(text: &str) -> (&str, &str) {
    let start = text.len() - text.trim_start().len();
    (&text[..start], &text[text.trim_end().len()..])
}

#[test]
fn no_placeholder_number_unit_or_code_is_changed() {
    let mut wrong = Vec::new();
    each(|at, id, en, entry| {
        let text = entry["text"].as_str().unwrap_or_default();
        let (want, have) = (
            marks("en", en),
            marks(at.rsplit('/').next().unwrap_or(at), text),
        );
        if want != have {
            wrong.push(format!(
                "{at}: {id}\n  en: {en}\n  is: {text}\n  {want:?}\n  {have:?}"
            ));
        }
        if text.trim().is_empty()
            || ends(text) != ends(en)
            || text.contains('\n') && !en.contains('\n')
        {
            wrong.push(format!(
                "{at}: {id}: empty, a new line, or not the spaces of the English at its ends"
            ));
        }
    });
    assert_none(wrong);
}

#[test]
fn each_catalog_says_that_no_native_speaker_reviewed_it() {
    for (name, _) in all_texts::all() {
        for (tag, own_name) in LANGUAGES {
            let own = file(name, tag);
            let note = own["_note"].as_str().unwrap_or_default();
            assert!(
                note.contains("Not reviewed by a native speaker"),
                "{name}/{tag}: {note}"
            );
            assert_eq!(own["_language"], *own_name);
        }
    }
    // A reviewed text is marked with the date of the review, never with a name.
    each(|at, id, _, entry| {
        if let Some(date) = entry.get("reviewed") {
            let date = date.as_str().unwrap_or_default();
            let good = date.len() == 10 && date.chars().all(|c| c.is_ascii_digit() || c == '-');
            assert!(good, "{at}: {id}: reviewed {date:?} is not a date");
        }
    });
}

#[test]
fn the_compiled_catalogs_are_the_files_and_a_missing_text_is_english() {
    for (tag, _) in LANGUAGES {
        let own = file("moldability-plugin", tag);
        for (id, _) in CATALOGS.english {
            assert_eq!(own[*id]["text"], CATALOGS.text(tag, id), "{tag}: {id}");
        }
        // SolidCraft takes a description of at most 240 characters.
        let about = CATALOGS.text(tag, "plugin.description");
        assert!(about.chars().count() <= 240, "{tag}: {about}");
    }
}

/// The names of the angles that a formula of `text` takes: `sin(angle)`, `tan(angle)`.
fn angles(text: &str) -> BTreeSet<&str> {
    let of = |function| text.split(function).skip(1);
    ["sin(", "cos(", "tan("]
        .into_iter()
        .flat_map(of)
        .filter_map(|rest| rest.split_once(')'))
        .map(|(name, _)| name)
        .collect()
}

#[test]
fn a_formula_names_its_angle_with_one_word() {
    let mut wrong = Vec::new();
    each(|at, id, en, entry| {
        let own = angles(entry["text"].as_str().unwrap_or_default());
        if own.len() != angles(en).len() {
            wrong.push(format!("{at}: {id}: {own:?} for {:?}", angles(en)));
        }
    });
    assert_none(wrong);
}

/// A machine's name can have any gender in German (`Spritzgießgerät`, `Spritzgießmaschine`), so the
/// article belongs to a word of the sentence: `die Maschine {machine}`.
#[test]
fn german_puts_no_article_before_the_name_of_a_machine() {
    let mut wrong = Vec::new();
    each(|at, id, en, entry| {
        let text = entry["text"].as_str().unwrap_or_default();
        let name = if en.contains("{name} ({machine})") {
            "{name}"
        } else {
            "{machine}"
        };
        let before = text.split(name).next().unwrap_or_default();
        let word = before.split_whitespace().last().unwrap_or_default();
        let articles = ["der", "die", "das", "dem", "den", "des"];
        if at.ends_with("/de")
            && en.contains("{machine}")
            && articles.contains(&word.to_lowercase().as_str())
        {
            wrong.push(format!("{at}: {id}: {text}"));
        }
    });
    assert_none(wrong);
}

/// A message that tells the user to press a button names it by the label of that button.
#[test]
fn a_message_names_a_button_by_its_label() {
    let mut wrong = Vec::new();
    for (tag, _) in LANGUAGES {
        for button in ["button.check", "button.make-mold"] {
            let (en, own) = (CATALOGS.text("en", button), CATALOGS.text(tag, button));
            for (id, text) in CATALOGS.english {
                let names_it =
                    text.contains(&format!("ress {en}")) || text.contains(&format!("({en}"));
                if names_it && !CATALOGS.text(tag, id).contains(own) {
                    wrong.push(format!("{tag}: {id} does not say {own}"));
                }
            }
        }
    }
    assert_none(wrong);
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
        "-gaps-agent",
    ] {
        let Ok(tsv) = std::fs::read_to_string(dir.join(format!("{lang}{part}.tsv"))) else {
            continue;
        };
        for line in tsv.lines().filter(|l| !l.starts_with('#')) {
            let cells: Vec<&str> = line.split('\t').collect();
            // The draft of a mold has a row of its own: in Dutch the word of the CAD command for
            // `draft` (aanzet) means feed, as the note of that row says.
            let named = cells.get(1).copied().unwrap_or_default();
            if named != term && (term, named) != ("draft", "draft angle") {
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
    let mut wrong = Vec::new();
    for (lang, _) in LANGUAGES {
        for term in SHOP_TERMS {
            let mut words = glossary(lang, term);
            assert!(!words.is_empty(), "data/glossary has no {lang} for {term}");
            words.extend(shop_words::more(lang, term));
            for (id, en) in CATALOGS.english {
                let got = CATALOGS.text(lang, id);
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
                let en = plain(&shop_words::without_programs(en));
                // An underscore joins a parameter name (`hinge_faces`), which names no term.
                let names_it = en
                    .split(|c: char| !c.is_alphabetic() && c != '_')
                    .any(|w| w.strip_suffix('s').unwrap_or(w) == term);
                let got = plain(got);
                if names_it && !words.iter().any(|w| got.contains(w.as_str())) {
                    wrong.push(format!(
                        "{lang}.json: {id} uses none of {words:?} for {term}: {got}"
                    ));
                }
            }
        }
    }
    assert_none(wrong);
}
