//! What the tests of one language's catalogs share (CamCraftLabs#1107): each text beside its English,
//! and the checks of one word for one thing, of replaced words and of corrected meanings.
//! Provenance: our own tests.

#[path = "../all_texts/mod.rs"]
mod all_texts;

use findings::letters::lower;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// `(id, English, text in `lang`)` of each text, the counted forms with the English of `x.other`.
pub fn texts(lang: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for (name, english) in all_texts::all() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../{name}/locales/{lang}.json"));
        let file = std::fs::read_to_string(path).expect("the catalog");
        let own: BTreeMap<String, Value> = serde_json::from_str(&file).expect("JSON");
        for (id, entry) in own.iter().filter(|(id, _)| !id.starts_with('_')) {
            let base = id.strip_suffix(".few").or_else(|| id.strip_suffix(".many"));
            let en = english
                .get(id)
                .or_else(|| english.get(&format!("{}.other", base?)));
            let en = en.unwrap_or_else(|| panic!("{id} has no English"));
            let text = entry["text"].as_str().expect("text");
            out.push((id.clone(), en.clone(), text.to_string()));
        }
    }
    out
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

/// `text` in lower case without code, placeholders and options (`--gate`), which stay English.
fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for (n, part) in text.split('`').enumerate() {
        if n % 2 == 0 {
            for c in part.chars() {
                inside = (inside || c == '{') && c != '}';
                out.push(if inside || c == '}' { ' ' } else { c });
            }
        }
    }
    let words = out.split_whitespace().filter(|w| !w.contains("--"));
    words.collect::<Vec<_>>().join(" ").to_lowercase()
}

/// True when the plain English `en` has `term` as a word of its own, in the singular or the plural.
fn names(en: &str, term: &str) -> bool {
    let start = |at: usize| !en[..at].ends_with(|c: char| c.is_alphanumeric() || "_-".contains(c));
    let end = |at: usize| {
        let rest = &en[at + term.len()..];
        let rest = rest.strip_prefix('s').unwrap_or(rest);
        !rest.starts_with(|c: char| c.is_alphanumeric() || "_-".contains(c))
    };
    en.match_indices(term).any(|(at, _)| start(at) && end(at))
}

/// The labels the panel shows, in lower case, longest first: they are fixed English names, as
/// code and options are, and name no shop term of the text of a language (CamCraftLabs#1533).
fn labels() -> Vec<String> {
    let mut out = Vec::new();
    for (_, english) in all_texts::all() {
        for (id, en) in english {
            if id.starts_with("button.")
                || id.starts_with("ribbon.")
                || (id.starts_with("entry.") && id.ends_with(".title"))
                || id.starts_with("panel.tab.")
            {
                out.push(en.to_lowercase());
            }
        }
    }
    out.sort_by_key(|label| std::cmp::Reverse(label.len()));
    out
}

/// Each English term of `terms` is one of its words in every text of `lang`.
pub fn one_word_for_one_thing(lang: &str, terms: &[(&str, &[&str])]) {
    let labels = labels();
    let mut wrong = Vec::new();
    for (id, en, text) in texts(lang) {
        // A usage text names options and their values.
        if id.ends_with(".usage") {
            continue;
        }
        let mut en = plain(&en);
        for label in &labels {
            en = en.replace(label, " ");
        }
        let own = lower(lang, &text);
        for (term, words) in terms {
            if names(&en, term) && !words.iter().any(|w| own.contains(w)) {
                wrong.push(format!("{id}: {term} is {words:?}\n  {en}\n  {text}"));
            }
        }
    }
    assert_none(wrong);
}

/// No text of `lang` has a word of `never`, given with the reason.
pub fn never_says(lang: &str, never: &[(&str, &str)]) {
    let mut wrong = Vec::new();
    for (id, _, text) in texts(lang) {
        for (word, why) in never {
            if lower(lang, &text).contains(word) {
                wrong.push(format!("{id}: {why}\n  {text}"));
            }
        }
    }
    assert_none(wrong);
}

/// The text of each id has its words, in upper or lower case.
pub fn says(lang: &str, wanted: &[(&str, &str)]) {
    let all = texts(lang);
    let mut wrong = Vec::new();
    for (id, words) in wanted {
        match all.iter().find(|(own, _, _)| own == id) {
            Some((_, _, text)) if lower(lang, text).contains(&lower(lang, words)) => {}
            Some((_, en, text)) => wrong.push(format!("{id}: no „{words}“\n  {en}\n  {text}")),
            None => wrong.push(format!("{id}: no such text")),
        }
    }
    assert_none(wrong);
}
