//! The plugin's user-visible text, from one catalog per language (locales/<lang>.json), keyed by
//! stable ids (CamCraftLabs#711's rule from the start). An unknown or missing language, and a key
//! that a catalog lacks, use English. The translations are our own, with the shop terms of
//! data/glossary, and not reviewed by a native speaker (each says so under [`NOTE`]). SolidCraft
//! does not yet tell a plugin the interface language, so [`LANGUAGE`] is English until its API
//! does.
//! Provenance: our own code.

use serde_json::{Map, Value};
use std::sync::OnceLock;

/// The language the plugin speaks until SolidCraft's plugin API names one.
pub const LANGUAGE: &str = "en";

/// The entry of a translated catalog that is about the catalog and is never shown.
pub const NOTE: &str = "_note";

/// Each catalog: (language, its JSON text). English is the first.
pub const CATALOGS: [(&str, &str); 24] = [
    ("en", include_str!("../locales/en.json")),
    ("ar", include_str!("../locales/ar.json")),
    ("bg", include_str!("../locales/bg.json")),
    ("cs", include_str!("../locales/cs.json")),
    ("da", include_str!("../locales/da.json")),
    ("de", include_str!("../locales/de.json")),
    ("es", include_str!("../locales/es.json")),
    ("fi", include_str!("../locales/fi.json")),
    ("fr", include_str!("../locales/fr.json")),
    ("hi", include_str!("../locales/hi.json")),
    ("hu", include_str!("../locales/hu.json")),
    ("it", include_str!("../locales/it.json")),
    ("ja", include_str!("../locales/ja.json")),
    ("ko", include_str!("../locales/ko.json")),
    ("nl", include_str!("../locales/nl.json")),
    ("no", include_str!("../locales/no.json")),
    ("pl", include_str!("../locales/pl.json")),
    ("pt", include_str!("../locales/pt.json")),
    ("ro", include_str!("../locales/ro.json")),
    ("ru", include_str!("../locales/ru.json")),
    ("sv", include_str!("../locales/sv.json")),
    ("tr", include_str!("../locales/tr.json")),
    ("uk", include_str!("../locales/uk.json")),
    ("zh-CN", include_str!("../locales/zh-CN.json")),
];

fn parse(text: &str) -> Map<String, Value> {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(m)) => m,
        _ => Map::new(),
    }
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
        // The Norwegian catalog is Bokmål; a Nynorsk reader gets it too, instead of English.
        "nb" | "nn" => "no",
        other => other,
    };
    CATALOGS.iter().position(|(l, _)| *l == wanted).unwrap_or(0)
}

/// The catalog of `lang`, or English's for a language without one. Each is parsed once, when it
/// is first asked for.
pub fn catalog(lang: &str) -> &'static Map<String, Value> {
    static PARSED: [OnceLock<Map<String, Value>>; CATALOGS.len()] =
        [const { OnceLock::new() }; CATALOGS.len()];
    let k = index_of(lang);
    PARSED[k].get_or_init(|| parse(CATALOGS[k].1))
}

/// The text of `key` in `lang`, English when `lang`'s catalog lacks it, the key itself when no
/// catalog has it (a test keeps that from happening).
pub fn text_in(lang: &str, key: &str) -> String {
    let get = |m: &Map<String, Value>| m.get(key).and_then(Value::as_str).map(String::from);
    get(catalog(lang))
        .or_else(|| get(catalog("en")))
        .unwrap_or_else(|| key.to_string())
}

/// The text of `key` in the plugin's language.
pub fn t(key: &str) -> String {
    text_in(LANGUAGE, key)
}

/// [`t`] with each `{name}` replaced by its value.
pub fn tf(key: &str, args: &[(&str, &str)]) -> String {
    let mut s = t(key);
    for (name, value) in args {
        s = s.replace(&format!("{{{name}}}"), value);
    }
    s
}
