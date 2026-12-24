//! The plugin's user-visible text, from one catalog per language (`locales/<lang>.json`), keyed by
//! stable ids (CamCraftLabs#1107, the way of the Make Parametric plugin, CamCraftLabs#742). An
//! unknown or missing language, and a key that a catalog lacks, use English. The translations are
//! our own, with the shop terms of `data/glossary/`, and not reviewed by a native speaker (each
//! catalog says so under [`NOTE`]; a reviewed one is marked under `_reviewed`, and a new run does
//! not overwrite it). SolidCraft does not yet tell a plugin the interface language
//! (tangency-labs/solidcraft#34120), so [`LANGUAGE`] is English until its API does.
//!
//! Each catalog becomes a static table at compile time (build.rs), because the plugin runs on a
//! counted budget: the `design.changed` listener on half of a fixed fuel (CamCraftLabs#566) and
//! `describe` on a fixed fuel (CamCraftLabs#384), so no JSON is parsed while the plugin runs. The
//! panel's declarations and the WIT records ask for the texts through [`findings::catalog::Lookup`],
//! a `fn(&'static str) -> &'static str`.
//!
//! Not from here: the text of a finding, a hint or a material, which the `mold` crate makes for
//! the command-line tool and the web page too, and the lines for SolidCraft's log.
//! Provenance: our own code.

use findings::catalog::fill;
use std::fmt::Display;

include!(concat!(env!("OUT_DIR"), "/locales_generated.rs"));

/// The language the plugin speaks until SolidCraft's plugin API names one.
pub const LANGUAGE: &str = "en";

/// The entry of a catalog that is about the catalog and is never shown.
pub const NOTE: &str = "_note";

/// Each catalog: (language, its JSON text). English is the first; the tests read the files as
/// written, and build.rs turns them into the tables below.
pub const CATALOGS: [(&str, &str); 3] = [
    ("en", include_str!("../locales/en.json")),
    ("de", include_str!("../locales/de.json")),
    ("nl", include_str!("../locales/nl.json")),
];

/// One catalog: its texts by id, sorted by id, as build.rs made them from its JSON file.
#[derive(Clone, Copy)]
pub struct Catalog {
    entries: &'static [(&'static str, &'static str)],
}

impl Catalog {
    /// The text of `id`, when this catalog has it.
    pub fn get(&self, id: &str) -> Option<&&'static str> {
        self.entries
            .binary_search_by(|(known, _)| (*known).cmp(id))
            .ok()
            .map(|i| &self.entries[i].1)
    }

    /// Whether this catalog has `id`.
    pub fn contains_key(&self, id: &str) -> bool {
        self.get(id).is_some()
    }

    /// Every id of this catalog, in order.
    pub fn keys(&self) -> impl Iterator<Item = &&'static str> {
        self.entries.iter().map(|(id, _)| id)
    }
}

impl IntoIterator for &Catalog {
    type Item = &'static (&'static str, &'static str);
    type IntoIter = std::slice::Iter<'static, (&'static str, &'static str)>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter()
    }
}

static EN: Catalog = Catalog {
    entries: GENERATED_EN,
};
static DE: Catalog = Catalog {
    entries: GENERATED_DE,
};
static NL: Catalog = Catalog {
    entries: GENERATED_NL,
};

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

/// The catalog of `lang`, or English's for a language without one. A test keeps the tables of
/// build.rs in step with [`CATALOGS`].
pub fn catalog(lang: &str) -> &'static Catalog {
    match CATALOGS[index_of(lang)].0 {
        "de" => &DE,
        "nl" => &NL,
        _ => &EN,
    }
}

/// The text of `key` in `lang`, English when `lang`'s catalog lacks it, the key itself when no
/// catalog has it (a test keeps that from happening).
pub fn text_in(lang: &str, key: &str) -> String {
    let get = |catalog: &Catalog| catalog.get(key).copied();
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
    catalog(LANGUAGE)
        .get(key)
        .or_else(|| catalog("en").get(key))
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

#[cfg(test)]
mod tests {
    use super::{CATALOGS, GENERATED_LANGS};

    /// build.rs makes a table for every catalog of [`CATALOGS`], and no other (CamCraftLabs#1107).
    #[test]
    fn every_catalog_has_its_table() {
        let mut langs: Vec<&str> = CATALOGS.iter().map(|(l, _)| *l).collect();
        langs.sort_unstable();
        let mut generated: Vec<&str> = GENERATED_LANGS.to_vec();
        generated.sort_unstable();
        assert_eq!(langs, generated);
    }
}
