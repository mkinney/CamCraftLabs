//! Compares a translated text with its English one (CamCraftLabs#1106), shared by the tests of the
//! crates with `locales/` (`#[path]`, as data_text_check): the placeholders, the numbers with
//! their sign and unit, the codes and the words that a user types. It cannot see a changed
//! meaning: another reader does that.
//! Provenance: our own tests.
#![allow(dead_code)]

#[path = "../../../../build-support/review.rs"]
mod review;

use findings::catalog::Catalogs;
use findings::plural;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// What a translation keeps after a number, longest first. `deg` and `inch` are words, which a
/// language may write its own way.
const UNITS: [&str; 22] = [
    "mm/tooth", "mm/rev", "mm/min", "m/min", "in/min", "mm^3", "mm^2", "mm", "cm", "µm", "µin",
    "uin", "rpm", "sfm", "ipm", "kW", "MiB", "MB", "ms", "%", "x", "m",
];

/// The unit at the start of `rest`, after at most one space or hyphen (`6 mm`, `6-mm-Werkzeug`).
/// Chinese and Japanese write `3 x` and `3 times` with one sign. The `m` of a word (`3 más`) is
/// no unit, and a Chinese sign may follow a unit at once.
fn unit(rest: &str) -> &'static str {
    let rest = rest
        .strip_prefix([' ', '-', '\u{a0}', '\u{202f}'])
        .unwrap_or(rest);
    if rest.starts_with('倍') {
        return "x";
    }
    let latin = |c: char| c.is_alphanumeric() && c < '\u{250}';
    let ends = |tail: &str| !tail.starts_with(latin);
    UNITS
        .iter()
        .find(|u| rest.strip_prefix(**u).is_some_and(ends))
        .copied()
        .unwrap_or_default()
}

/// The length of the value at the start of `s`: `{name}`, or digits with `.`, `,` or `/` between
/// digits (`6.35`, `1/4`). 0 when none starts there.
fn value(s: &str) -> usize {
    if s.starts_with('{') {
        return s.find('}').map_or(0, |end| end + 1);
    }
    let bytes = s.as_bytes();
    let digit = |i: usize| bytes.get(i).is_some_and(u8::is_ascii_digit);
    let mut n = 0;
    while digit(n) || (n > 0 && matches!(bytes.get(n), Some(b'.' | b',' | b'/')) && digit(n + 1)) {
        n += 1;
    }
    n
}

/// Every value of `text` with the sign and the capital letters before it and the unit after it
/// (`+0.5 mm`, `M6`, `D{d}`, `{k} x`), sorted.
fn values(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        let n = value(&text[at..]);
        if n == 0 {
            at += c.len_utf8();
            continue;
        }
        let before = &text[..at];
        let letters = before.trim_end_matches(|c: char| c.is_ascii_uppercase());
        let code = &before[letters.len()..];
        let other = letters.strip_suffix(['+', '-']);
        let sign = other
            .filter(|o| !o.ends_with(|c: char| c.is_alphanumeric() || c == '}' || c == '/'))
            .map_or("", |o| &letters[o.len()..]);
        let end = at + n;
        out.push(format!(
            "{sign}{code}{} {}",
            &text[at..end],
            unit(&text[end..])
        ));
        at = end;
    }
    out.sort();
    out
}

/// The parts of `text` between backticks, and its rule ids.
fn typed(text: &str) -> Vec<String> {
    let mut out: Vec<String> = text
        .split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect();
    let id = |c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-');
    out.extend(
        text.split(id)
            .filter(|w| w.starts_with("MACH-"))
            .map(|w| w.trim_end_matches('-').to_string()),
    );
    out.sort();
    out
}

/// What is wrong with `text` as a translation of `english`; empty when nothing is.
pub fn errors(english: &str, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    if text.trim().is_empty() {
        out.push("no text".to_string());
    }
    if text.contains(['\n', '\r']) != english.contains(['\n', '\r']) {
        out.push("a line break".to_string());
    }
    // `3 times` and `3 diameters` have the sign for times in Chinese and Japanese.
    let (mut english, mut text) = (english.to_string(), text.to_string());
    if english.contains(" diameters") {
        text = text.replace('倍', "");
    } else if text.contains('倍') {
        english = english.replace(" times ", " x ");
    }
    let (english, text) = (english.as_str(), text.as_str());
    for (what, read) in [
        (
            "numbers, units or placeholders",
            values as fn(&str) -> Vec<String>,
        ),
        ("typed words or rule ids", typed),
    ] {
        let (a, b) = (read(english), read(text));
        if a != b {
            out.push(format!("{what}: {a:?} in English, {b:?} here"));
        }
    }
    out
}

/// What is wrong with the translated catalogs: an English id that a language does not have, an id
/// that is not English, or a text that [`errors`] refuses. `data` holds the texts of the data
/// files as (id, English).
pub fn catalog_errors(catalogs: &Catalogs, data: &[(String, String)]) -> Vec<String> {
    let own = catalogs.english.iter().copied();
    let english: BTreeMap<&str, &str> = own
        .chain(data.iter().map(|(id, en)| (id.as_str(), en.as_str())))
        .collect();
    let mut out = Vec::new();
    for (tag, entries) in catalogs.languages() {
        let have: BTreeMap<&str, &str> = entries.iter().copied().collect();
        for (id, en) in &english {
            match have.get(id) {
                None => out.push(format!("{tag}: no text for `{id}`")),
                Some(text) => out.extend(
                    errors(en, text)
                        .into_iter()
                        .map(|e| format!("{tag}: `{id}`: {e}")),
                ),
            }
        }
        // A language whose counts need them has a `x.few` and a `x.many` text for every counted
        // English pair, read against the pair's other text (CamCraftLabs#1106).
        if plural::has_forms(tag) {
            for (id, _) in catalogs.english {
                let Some(base) = id.strip_suffix(".one") else {
                    continue;
                };
                let Some(en) = english.get(format!("{base}.other").as_str()) else {
                    continue;
                };
                for suffix in ["few", "many"] {
                    let derived = format!("{base}.{suffix}");
                    match have.get(derived.as_str()) {
                        None => out.push(format!("{tag}: no text for `{derived}`")),
                        Some(text) => out.extend(
                            errors(en, text)
                                .into_iter()
                                .map(|e| format!("{tag}: `{derived}`: {e}")),
                        ),
                    }
                }
            }
        }
        let extra = have.keys().filter(|id| {
            if english.contains_key(*id) {
                return false;
            }
            plural::form_base(tag, id).is_none_or(|base| {
                !english.contains_key(format!("{base}.one").as_str())
                    || !english.contains_key(format!("{base}.other").as_str())
            })
        });
        out.extend(extra.map(|id| format!("{tag}: `{id}` is not an English id")));
    }
    out
}

/// What is wrong with the files of `locales/` themselves: each has a word on whether a native
/// speaker has reviewed it (CamCraftLabs#1633), and its `_reviewed` list names texts of the file.
/// Gives the tags too.
pub fn file_errors(locales: &Path) -> (BTreeSet<String>, Vec<String>) {
    let (mut tags, mut out) = (BTreeSet::new(), Vec::new());
    for dir in std::fs::read_dir(locales).expect("locales").flatten() {
        tags.insert(dir.file_name().to_string_lossy().to_ascii_lowercase());
        for file in std::fs::read_dir(dir.path()).expect("language").flatten() {
            let at = file.path().display().to_string();
            let json = std::fs::read_to_string(file.path()).expect("file");
            let read: serde_json::Value = serde_json::from_str(&json).expect("json");
            let note = read["_note"].as_str().unwrap_or_default();
            if let Err(why) = review::reviewed(note) {
                out.push(format!(
                    "{at}: `_note` has no word on whether a native speaker reviewed it: {why}"
                ));
            }
            let reviewed = read["_reviewed"].as_array().cloned().unwrap_or_default();
            for id in &reviewed {
                if read[id.as_str().unwrap_or_default()].as_str().is_none() {
                    out.push(format!(
                        "{at}: `_reviewed` names {id}, which it does not have"
                    ));
                }
            }
        }
    }
    (tags, out)
}
