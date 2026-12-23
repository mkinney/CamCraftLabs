//! The translated catalogs of Moldability (CamCraftLabs#1107) against the English texts: each has
//! every text and no other, made from the English of today, with the same placeholders, numbers,
//! units and codes, and says that no native speaker has reviewed it.
//! Provenance: our own tests.

mod all_texts;
mod marks;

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
fn the_three_crates_have_the_same_languages_and_the_first_two_are_there() {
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
            .collect();
        assert_eq!(
            files.iter().map(String::as_str).collect::<BTreeSet<_>>(),
            tags,
            "{name}"
        );
    }
    assert_eq!(LANGUAGES, mold::catalog::LANGUAGES);
    assert_eq!(LANGUAGES, machinability::text::LANGUAGES);
}

#[test]
fn each_language_has_every_text_and_no_other() {
    let mut wrong = Vec::new();
    for (name, english) in all_texts::all() {
        for (tag, _) in LANGUAGES {
            let own = file(name, tag);
            let missing = english.keys().filter(|id| !own.contains_key(*id));
            wrong.extend(missing.map(|id| format!("{name}/{tag}: no text for {id}")));
            let extra = own
                .keys()
                .filter(|id| !id.starts_with('_') && !english.contains_key(*id));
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
    // Machinability's own findings are not translated: a German mold report never asks for them.
    let texts = machinability::text::CATALOGS;
    assert_eq!(
        texts.text("de", "corner.sharp.measure"),
        texts.text("en", "corner.sharp.measure")
    );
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
