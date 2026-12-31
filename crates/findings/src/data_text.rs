//! The texts that a data file holds (CamCraftLabs#711): a rule's title, explanation, fixes and
//! trade-offs, the names and notes of a table. The file stays the English text, with its sources
//! beside it, and each text that a user reads has a stable id made from where it is in the file:
//! `mold.rule.CAST-DRAFT.suggestions.d4fdb124.fix`. Another language's catalog may hold a text for
//! that id; reading the file in that language puts it in the place of the English one, and a text
//! that the language does not have stays English.
//!
//! An item of a list is named by its `id`, or else by a short hash of its English texts
//! ([`DataTexts::item_key`]), never by its place: a list put in another order keeps each
//! translation with its own item, and an item whose English changes gets a new id, so the old
//! translation is refused by the catalog checks instead of being shown beside the new text.
//!
//! Every value of a shown field that has a word in it has an id, one word too (`honing`), except
//! the words that the code matches there ([`DataTexts::matched`]: `under`, the material group
//! `plastic`); a value with no word (`400 W`, the group letter `P`) stays as it is.
//!
//! Every field of a kind of file is either shown (its texts have ids) or named as not shown (a
//! source, a page, an id that the code matches), so that a test can refuse a new text field that
//! nobody has looked at ([`DataTexts::unclassified`]).
//! Provenance: our own code; the hash is FNV-1a (32 bits), a public-domain hash.

use crate::catalog::{Catalogs, text_key};
use serde::de::DeserializeOwned;
use serde_json::Value;

/// Where the texts of one kind of data file are, and which catalogs translate them.
#[derive(Debug, Clone, Copy)]
pub struct DataTexts {
    pub catalogs: Catalogs,
    /// The start of every id of the kind: `mold.rule`, `machinability.materials`.
    pub prefix: &'static str,
    /// The fields whose texts a user reads.
    pub shown: &'static [&'static str],
    /// The fields that hold words that no user reads as a text to translate: sources, pages,
    /// ids, units, and words that the code matches.
    pub not_shown: &'static [&'static str],
    /// The values of a shown field that the code matches, so they keep no id: `under`, `about`.
    pub matched: &'static [&'static str],
}

impl DataTexts {
    /// The file `key` (a rule id, or "" for a file that is one table) read as `T`, each shown text
    /// in `language` when that language's catalog has it. English reads the file as it is.
    pub fn parse<T: DeserializeOwned>(
        &self,
        language: &str,
        key: &str,
        json: &str,
    ) -> serde_json::Result<T> {
        if self.shown.is_empty() || !self.catalogs.translates(language) {
            return serde_json::from_str(json);
        }
        let mut value: Value = serde_json::from_str(json)?;
        self.walk(key, &mut value, &mut |id, text| {
            if let Some(own) = self.catalogs.own(language, &id) {
                *text = own.to_string();
            }
        });
        serde_json::from_value(value)
    }

    /// Every shown text of the file `key`, as (id, English), the fields of an object by name.
    pub fn english(&self, key: &str, json: &str) -> serde_json::Result<Vec<(String, String)>> {
        let mut value: Value = serde_json::from_str(json)?;
        let mut out = Vec::new();
        self.walk(key, &mut value, &mut |id, text| {
            out.push((id, text.clone()))
        });
        Ok(out)
    }

    /// The fields of `json` that hold a word and are neither shown nor named as not shown, as
    /// `field: "text"`, one per field: a test refuses them.
    pub fn unclassified(&self, json: &str) -> serde_json::Result<Vec<String>> {
        let value: Value = serde_json::from_str(json)?;
        let mut out = Vec::new();
        self.fields(&value, "", &mut out);
        Ok(out)
    }

    fn fields(&self, value: &Value, field: &str, out: &mut Vec<String>) {
        match value {
            Value::Object(map) => map.iter().for_each(|(k, v)| self.fields(v, k, out)),
            Value::Array(items) => items.iter().for_each(|v| self.fields(v, field, out)),
            Value::String(s) if has_a_word(s) => {
                let known = self.shown.contains(&field) || self.not_shown.contains(&field);
                let line = format!("{field}: {s:?}");
                if !known && !out.iter().any(|o| o.starts_with(&format!("{field}: "))) {
                    out.push(line);
                }
            }
            _ => {}
        }
    }

    /// True when the value `s` of the field `field` is a text with an id.
    fn is_shown(&self, field: &str, s: &str) -> bool {
        self.shown.contains(&field) && has_a_word(s) && !self.matched.contains(&s)
    }

    /// The name of an item of a list in its id: its own `id`, else the FNV-1a hash of its shown
    /// English texts, as 8 hex digits. Two items with the same texts share their ids and texts.
    pub fn item_key(&self, item: &Value, field: &str) -> String {
        if let Some(id) = item.get("id").and_then(Value::as_str) {
            return id.to_string();
        }
        let mut texts = Vec::new();
        self.texts_of(item, field, &mut texts);
        text_key(&texts.join("\u{1f}"))
    }

    fn texts_of<'a>(&self, value: &'a Value, field: &str, out: &mut Vec<&'a str>) {
        match value {
            Value::Object(map) => {
                // The order of the keys does not name the item: a workspace build unifies
                // serde_json's `preserve_order` feature into every crate (CamCraftLabs#1505), and
                // the catalogs' ids were made with the keys in their alphabetical order. Read them
                // in that order always, so an item's hash is the same in every build.
                let mut keys: Vec<&String> = map.keys().collect();
                keys.sort();
                for k in keys {
                    if let Some(v) = map.get(k) {
                        self.texts_of(v, k, out);
                    }
                }
            }
            Value::Array(items) => items.iter().for_each(|v| self.texts_of(v, field, out)),
            Value::String(s) if self.is_shown(field, s) => out.push(s),
            _ => {}
        }
    }

    /// Calls `f` with the id and the text of each shown text. A field of the file's top level that
    /// is named as not shown (its `note` for maintainers) is skipped, even where a field of that
    /// name is shown deeper in the file (a material's `note`).
    fn walk(&self, key: &str, value: &mut Value, f: &mut dyn FnMut(String, &mut String)) {
        let mut path = vec![self.prefix.to_string()];
        if !key.is_empty() {
            path.push(key.to_string());
        }
        if let Value::Object(map) = value {
            for (k, v) in map.iter_mut() {
                if !self.not_shown.contains(&k.as_str()) {
                    path.push(k.clone());
                    self.walk_in(v, k, &mut path, f);
                    path.pop();
                }
            }
        }
    }

    fn walk_in(
        &self,
        value: &mut Value,
        field: &str,
        path: &mut Vec<String>,
        f: &mut dyn FnMut(String, &mut String),
    ) {
        match value {
            Value::Object(map) => {
                for (k, v) in map.iter_mut() {
                    path.push(k.clone());
                    self.walk_in(v, k, path, f);
                    path.pop();
                }
            }
            Value::Array(items) => {
                for v in items.iter_mut() {
                    path.push(self.item_key(v, field));
                    self.walk_in(v, field, path, f);
                    path.pop();
                }
            }
            Value::String(s) if self.is_shown(field, s) => {
                f(path.join("."), s);
            }
            _ => {}
        }
    }
}

/// True when `s` has a word in it: two letters together (`honing`, `Aluminium 6061`, `ZA-12`). A
/// group letter (`P`), a number or a unit after a number (`400 W`, `50 C`) has none.
pub fn has_a_word(s: &str) -> bool {
    let c: Vec<char> = s.chars().collect();
    c.windows(2)
        .any(|w| w[0].is_alphabetic() && w[1].is_alphabetic())
}

#[cfg(test)]
#[path = "data_text_tests.rs"]
mod tests;
