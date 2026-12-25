//! The plugin's user-visible text: the frame's catalog (`locales/en.json`) and one catalog per
//! recipe (`things/<name>/en.json`), keyed by stable ids (CamCraftLabs#711's rule). A recipe's
//! keys start with its name, so two recipes never share one. SolidCraft does not yet tell a
//! plugin the interface language, so there is one language until its API does.
//! Provenance: our own code.

use crate::things;
use serde_json::{Map, Value};
use std::sync::OnceLock;

const FRAME: &str = include_str!("../locales/en.json");

/// Each catalog: whose it is, and its JSON text.
pub fn catalogs() -> Vec<(&'static str, &'static str)> {
    let mut all = vec![("frame", FRAME)];
    all.extend(things::ALL.iter().map(|t| (t.id, t.texts)));
    all
}

/// Every text of the plugin, parsed once.
pub fn catalog() -> &'static Map<String, Value> {
    static PARSED: OnceLock<Map<String, Value>> = OnceLock::new();
    PARSED.get_or_init(|| {
        let mut all = Map::new();
        for (_, text) in catalogs() {
            if let Ok(Value::Object(m)) = serde_json::from_str(text) {
                all.extend(m);
            }
        }
        all
    })
}

/// The text of `key`; the key itself when no catalog has it (a test keeps that from happening).
pub fn t(key: &str) -> String {
    catalog()
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or(key)
        .to_string()
}

/// [`t`] with each `{name}` replaced by its value.
pub fn tf(key: &str, args: &[(&str, &str)]) -> String {
    let mut s = t(key);
    for (name, value) in args {
        s = s.replace(&format!("{{{name}}}"), value);
    }
    s
}
