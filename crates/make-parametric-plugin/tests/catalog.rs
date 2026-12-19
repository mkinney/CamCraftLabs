//! The language catalog (CamCraftLabs#711's rule): every key the code asks for is in the English
//! catalog, every key of the catalog is used, an unknown language falls back to English, and no
//! user-visible sentence is written in the code instead of the catalog. CamCraftLabs#742.

use make_parametric_plugin::text::{self, CATALOGS};
use std::fs;
use std::path::Path;

/// Each Rust source of the crate, with its path.
fn sources() -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut dirs = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(dir) = dirs.pop() {
        for e in fs::read_dir(&dir).expect("src").flatten() {
            let p = e.path();
            if p.is_dir() {
                dirs.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let text = fs::read_to_string(&p).expect("read");
                out.push((p.display().to_string(), text));
            }
        }
    }
    out
}

/// The string literals of `line` (no escapes in this crate's texts).
fn literals(line: &str) -> Vec<&str> {
    line.split('"').skip(1).step_by(2).collect()
}

/// Every catalog key the code names: the literals that are keys of the English catalog.
fn used_keys() -> Vec<String> {
    let en = text::catalog("en");
    let mut keys = Vec::new();
    for (_, text) in sources() {
        for line in text.lines() {
            keys.extend(
                literals(line)
                    .into_iter()
                    .filter(|l| en.contains_key(*l))
                    .map(String::from),
            );
        }
    }
    keys
}

#[test]
fn every_key_asked_for_is_in_the_catalog() {
    let en = text::catalog("en");
    for (path, text) in sources() {
        for line in text.lines() {
            for call in ["t(\"", "tf(\""] {
                let mut parts = line.split(call);
                let mut before = parts.next().unwrap_or_default();
                for part in parts {
                    // `get("x")` also ends in `t("`: only a call of `t` or `tf` itself counts.
                    let is_call = !before.ends_with(|c: char| c.is_alphanumeric() || c == '_');
                    let key = part.split('"').next().unwrap_or_default();
                    assert!(
                        !is_call || en.contains_key(key),
                        "{path}: no key {key} in en.json"
                    );
                    before = part;
                }
            }
        }
    }
}

#[test]
fn every_key_of_the_catalog_is_used() {
    let used = used_keys();
    for key in text::catalog("en").keys() {
        assert!(used.contains(key), "en.json: {key} is used nowhere");
    }
}

#[test]
fn an_unknown_language_or_key_falls_back() {
    assert_eq!(text::text_in("xx", "panel.title"), "Make Parametric");
    assert_eq!(text::text_in("en", "no.such.key"), "no.such.key");
    assert_eq!(CATALOGS[0].0, "en");
    assert_eq!(
        text::tf("panel.used_by", &[("n", "2"), ("owners", "Hole1, Hole2")]),
        "2: Hole1, Hole2",
        "placeholders are filled"
    );
}

/// True for a literal that reads as a sentence a person sees: three or more words, the first
/// capitalised, no code characters.
fn reads_as_a_sentence(s: &str) -> bool {
    let words: Vec<&str> = s.split_whitespace().collect();
    words.len() >= 3
        && words[0].starts_with(|c: char| c.is_ascii_uppercase())
        && !s.contains(['{', '`', '/', '='])
}

#[test]
fn no_user_visible_sentence_is_written_in_the_code() {
    for (path, text) in sources() {
        for (n, line) in text.lines().enumerate() {
            let code = line.trim_start();
            if code.starts_with("//") {
                continue;
            }
            for l in literals(line) {
                assert!(
                    !reads_as_a_sentence(l),
                    "{path}:{}: {l:?} belongs in locales/en.json",
                    n + 1
                );
            }
        }
    }
}
