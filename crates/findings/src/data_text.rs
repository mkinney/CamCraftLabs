//! The texts that a data file holds (CamCraftLabs#711): a rule's title, explanation, fixes and
//! trade-offs, the names and notes of a table. The file stays the English text, with its sources
//! beside it, and each text that a user reads has a stable id made from where it is in the file:
//! `mold.rule.CAST-DRAFT.suggestions.0.fix`. Another language's catalog may hold a text for that
//! id; reading the file in that language puts it in the place of the English one, and a text that
//! the language does not have stays English.
//!
//! Only a value that reads as words has an id: an id, a unit or a word that the code matches in a
//! shown field (`under`, the material group `P`) stays as it is in every language.
//!
//! Every field of a kind of file is either shown (its texts have ids) or named as not shown (a
//! source, a page, an id that the code matches), so that a test can refuse a new text field that
//! nobody has looked at ([`DataTexts::unclassified`]).
//! Provenance: our own code.

use crate::catalog::Catalogs;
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

    /// The fields of `json` that hold a text and are neither shown nor named as not shown, as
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
            Value::String(s) if reads_as_text(s) => {
                let known = self.shown.contains(&field) || self.not_shown.contains(&field);
                let line = format!("{field}: {s:?}");
                if !known && !out.iter().any(|o| o.starts_with(&format!("{field}: "))) {
                    out.push(line);
                }
            }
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
                for (i, v) in items.iter_mut().enumerate() {
                    path.push(i.to_string());
                    self.walk_in(v, field, path, f);
                    path.pop();
                }
            }
            Value::String(s) if self.shown.contains(&field) && reads_as_text(s) => {
                f(path.join("."), s);
            }
            _ => {}
        }
    }
}

/// True for words that a person reads: two letters together and a space, or a capital and a
/// small letter at the start (`Aluminium`). An id (`aluminum-6061`) or a unit (`mm`) is none.
pub fn reads_as_text(s: &str) -> bool {
    let c: Vec<char> = s.chars().collect();
    let word = c
        .windows(2)
        .any(|w| w[0].is_alphabetic() && w[1].is_alphabetic());
    let title = matches!(c.as_slice(), [a, b, ..] if a.is_uppercase() && b.is_lowercase());
    title || (word && s.contains(' '))
}

#[cfg(test)]
#[path = "data_text_tests.rs"]
mod tests;
