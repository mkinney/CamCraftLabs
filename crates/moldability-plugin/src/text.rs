//! The plugin's user-visible text, from one catalog per language (`locales/<lang>.json`), keyed by
//! stable ids (CamCraftLabs#1107, the way of the Make Parametric plugin, CamCraftLabs#742). An
//! unknown or missing language, and a key that a catalog lacks, use English. The translations are
//! our own, with the shop terms of `data/glossary/`, and not reviewed by a native speaker (each
//! catalog says so under [`NOTE`]; a reviewed one is marked under `_reviewed`, and a new run does
//! not overwrite it). SolidCraft does not yet tell a plugin the interface language
//! (tangency-labs/solidcraft#34120), so [`LANGUAGE`] is English until its API does.
//!
//! Each catalog is parsed once, when it is first asked for, and its texts live as long as the
//! process: the panel's declarations and the WIT records ask for them through
//! [`findings::catalog::Lookup`], a `fn(&'static str) -> &'static str`, and SolidCraft calls
//! `describe` on a fixed fuel (CamCraftLabs#384).
//!
//! Not from here: the text of a finding, a hint or a material, which the `mold` crate makes for
//! the command-line tool and the web page too, and the lines for SolidCraft's log.
//! Provenance: our own code.

use findings::catalog::fill;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt::Display;
use std::sync::OnceLock;

/// The language the plugin speaks until SolidCraft's plugin API names one.
pub const LANGUAGE: &str = "en";

/// The entry of a catalog that is about the catalog and is never shown.
pub const NOTE: &str = "_note";

/// Each catalog: (language, its JSON text). English is the first.
pub const CATALOGS: [(&str, &str); 3] = [
    ("en", include_str!("../locales/en.json")),
    ("de", include_str!("../locales/de.json")),
    ("nl", include_str!("../locales/nl.json")),
];

/// One catalog as id to text. A key that is not a text (there are none) is skipped, and a test
/// reads every file as written.
fn parse(text: &str) -> BTreeMap<&'static str, &'static str> {
    let mut out = BTreeMap::new();
    if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(text) {
        for (key, value) in map {
            if let Value::String(text) = value {
                let id: &'static str = Box::leak(key.into_boxed_str());
                let text: &'static str = Box::leak(text.into_boxed_str());
                out.insert(id, text);
            }
        }
    }
    out
}

/// The place in [`CATALOGS`] of the catalog that serves the language tag `lang` (`de`, `de-AT`,
/// `zh_CN`), English's when none does. Traditional Chinese is not served by the simplified one.
fn index_of(lang: &str) -> usize {
    let tag = lang.replace('_', "-").to_ascii_lowercase();
    let mut parts = tag.split('-');
    let primary = parts.next().unwrap_or_default();
    let traditional = parts.any(|p| matches!(p, "hant" | "tw" | "hk" | "mo"));
    let wanted = match primary {
        "zh" if traditional && !tag.contains("-hans") => "en",
        "zh" => "zh-CN",
        // The Norwegian catalog would be Bokmål; a Nynorsk reader gets it too, instead of English.
        "nb" | "nn" => "no",
        other => other,
    };
    CATALOGS.iter().position(|(l, _)| *l == wanted).unwrap_or(0)
}

/// The catalog of `lang`, or English's for a language without one. Each is parsed once, when it
/// is first asked for; its texts are leaked once, so a lookup gives a `&'static str` (the module
/// comment).
pub fn catalog(lang: &str) -> &'static BTreeMap<&'static str, &'static str> {
    static PARSED: [OnceLock<BTreeMap<&'static str, &'static str>>; CATALOGS.len()] =
        [const { OnceLock::new() }; CATALOGS.len()];
    let k = index_of(lang);
    PARSED[k].get_or_init(|| parse(CATALOGS[k].1))
}

/// The text of `key` in `lang`, English when `lang`'s catalog lacks it, the key itself when no
/// catalog has it (a test keeps that from happening).
pub fn text_in(lang: &str, key: &str) -> String {
    let get = |m: &BTreeMap<&'static str, &'static str>| m.get(key).copied();
    get(catalog(lang))
        .or_else(|| get(catalog("en")))
        .map(String::from)
        .unwrap_or_else(|| key.to_string())
}

/// The user's language. SolidCraft's plugin API does not give it yet, so it is English. This is
/// the one place to read it from when the API has it.
pub fn language() -> &'static str {
    LANGUAGE
}

/// The text `key`.
pub fn t(key: &'static str) -> &'static str {
    let en = catalog("en");
    catalog(LANGUAGE)
        .get(key)
        .or_else(|| en.get(key))
        .copied()
        .unwrap_or(key)
}

/// The text `key` with its `{name}` placeholders filled from `args`.
pub fn tf(key: &'static str, args: &[(&str, &dyn Display)]) -> String {
    fill(t(key), args)
}

/// The text for the number `n`, `one` or `other`, with `{n}` and `args` filled. Two forms are
/// enough for English; a language with more needs its rule here before its catalog.
pub fn tn(
    (one, other): (&'static str, &'static str),
    n: usize,
    args: &[(&str, &dyn Display)],
) -> String {
    let mut all: Vec<(&str, &dyn Display)> = vec![("n", &n)];
    all.extend_from_slice(args);
    tf(if n == 1 { one } else { other }, &all)
}

/// An error about the dialog field or parameter `field`.
pub fn field_error(field: &str, reason: &str) -> String {
    tf("error.field", &[("field", &field), ("reason", &reason)])
}

/// The word for a severity id of the shared findings form (`will_fail`, `costly`, ...).
pub fn severity(id: &str) -> &'static str {
    t(match id {
        "unsafe" => "severity.unsafe",
        "will_fail" => "severity.will_fail",
        "costly" => "severity.costly",
        _ => "severity.note",
    })
}
