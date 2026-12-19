//! The plugin's user-visible text, from one catalog per language (locales/<lang>.json), keyed by
//! stable ids (CamCraftLabs#711's rule from the start). English only for now; an unknown or
//! missing language, and a key that a catalog lacks, use English. SolidCraft does not yet tell a
//! plugin the interface language, so [`LANGUAGE`] is English until its API does.
//! Provenance: our own code.

use serde_json::{Map, Value};
use std::sync::OnceLock;

/// The language the plugin speaks until SolidCraft's plugin API names one.
pub const LANGUAGE: &str = "en";

/// Each catalog: (language, its JSON text).
pub const CATALOGS: [(&str, &str); 1] = [("en", include_str!("../locales/en.json"))];

fn parse(text: &str) -> Map<String, Value> {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(m)) => m,
        _ => Map::new(),
    }
}

/// The catalog of `lang`, or English's for a language without one.
pub fn catalog(lang: &str) -> &'static Map<String, Value> {
    static EN: OnceLock<Map<String, Value>> = OnceLock::new();
    // Only English exists; a new language adds its own OnceLock here and in CATALOGS.
    let _ = lang;
    EN.get_or_init(|| parse(CATALOGS[0].1))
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
