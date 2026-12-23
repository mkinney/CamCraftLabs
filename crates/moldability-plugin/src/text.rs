//! The plugin's texts by id, in the user's language (CamCraftLabs#711). English (text/en.rs) is
//! the fallback catalog. Another language is a file locales/<tag>.json (CamCraftLabs#1107), which
//! build.rs collects; a text that it does not have stays English. The tests (tests/text.rs)
//! refuse a text written in the code and an id that the catalog does not have.
//!
//! Not from here: the text of a finding, a hint or a material, which the `mold` crate makes for
//! the command-line tool and the web page too, and the lines for SolidCraft's log.
//! Provenance: our own code.

use plugin_panel::text::{Catalogs, fill};
use std::fmt::Display;

mod en;
mod locales {
    include!(concat!(env!("OUT_DIR"), "/locales.rs"));
}

pub const CATALOGS: Catalogs = Catalogs {
    english: en::ENTRIES,
    others: locales::LOCALES,
};

/// The languages of locales/, as (tag, the language's own name).
pub const LANGUAGES: &[(&str, &str)] = locales::LANGUAGES;

/// The user's language, the same as the findings'. SolidCraft's plugin API does not give it yet, so
/// nothing sets it and it is English.
pub fn language() -> &'static str {
    machinability::text::language()
}

/// The text `id`.
pub fn t(id: &'static str) -> &'static str {
    CATALOGS.text(language(), id)
}

/// The text `id` with its `{name}` placeholders filled from `args`.
pub fn tf(id: &'static str, args: &[(&str, &dyn Display)]) -> String {
    fill(t(id), args)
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
