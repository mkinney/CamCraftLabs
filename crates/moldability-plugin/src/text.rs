//! The plugin's texts by id, in the user's language (CamCraftLabs#711, #1107). English is
//! locales/en.json, the catalog that every other language falls back to. Another language is a file
//! locales/<tag>.json with the key of the English text beside each translation; a text that it does
//! not have stays English. build.rs makes a table of each file, so no JSON is parsed while the
//! plugin runs on its fixed fuel (CamCraftLabs#384, #566). The tests (tests/text.rs) refuse a text
//! written in the code and an id that the catalog does not have.
//!
//! Not from here: the text of a finding, a hint or a material, which the `mold` crate makes for
//! the command-line tool and the web page too, and the lines for SolidCraft's log.
//! Provenance: our own code.

use plugin_panel::text::{Catalogs, fill};
use std::fmt::Display;

mod names;
pub use names::language_choices;

mod locales {
    include!(concat!(env!("OUT_DIR"), "/locales.rs"));
}

mod reviewed {
    include!(concat!(env!("OUT_DIR"), "/reviewed.rs"));
}

/// The languages whose catalogs say that a native speaker reviewed them (CamCraftLabs#1633): the
/// Settings and the saved report drop the machine-translation notice for these.
pub use reviewed::REVIEWED;

pub const CATALOGS: Catalogs = Catalogs {
    english: locales::ENGLISH,
    others: locales::OTHERS,
};

/// The languages of locales/, as (tag, the language's own name).
pub const LANGUAGES: &[(&str, &str)] = locales::LANGUAGES;

/// The user's language, the same as the findings'. SolidCraft's plugin API does not give the
/// window's, so the user chooses it in the Settings (CamCraftLabs#1504): the component reads the
/// chosen tag from the user storage and runs the call inside `machinability::text::with_language`.
pub fn language() -> &'static str {
    machinability::text::language()
}

/// The texts that count of this plugin, each as `(one, few, many, other)`. The `few` and `many`
/// ids are only in the catalogs of the languages whose counts need them (CamCraftLabs#1107);
/// tests/translations.rs refuses a counted English pair that is not here.
pub const COUNTED: &[(&str, &str, &str, &str)] = &[
    (
        "fix.both.one",
        "fix.both.few",
        "fix.both.many",
        "fix.both.other",
    ),
    (
        "fix.draft.one",
        "fix.draft.few",
        "fix.draft.many",
        "fix.draft.other",
    ),
    (
        "fix.inside.one",
        "fix.inside.few",
        "fix.inside.many",
        "fix.inside.other",
    ),
    (
        "fix.outside.one",
        "fix.outside.few",
        "fix.outside.many",
        "fix.outside.other",
    ),
    (
        "step.clean.tips.one",
        "step.clean.tips.few",
        "step.clean.tips.many",
        "step.clean.tips.other",
    ),
    (
        "step.draft.one",
        "step.draft.few",
        "step.draft.many",
        "step.draft.other",
    ),
    (
        "step.outside.one",
        "step.outside.few",
        "step.outside.many",
        "step.outside.other",
    ),
    (
        "step.outside_too.one",
        "step.outside_too.few",
        "step.outside_too.many",
        "step.outside_too.other",
    ),
    (
        "step.place.curved.one",
        "step.place.curved.few",
        "step.place.curved.many",
        "step.place.curved.other",
    ),
    (
        "step.place.flat.one",
        "step.place.flat.few",
        "step.place.flat.many",
        "step.place.flat.other",
    ),
    (
        "step.place.hole.one",
        "step.place.hole.few",
        "step.place.hole.many",
        "step.place.hole.other",
    ),
    (
        "step.place.inside.one",
        "step.place.inside.few",
        "step.place.inside.many",
        "step.place.inside.other",
    ),
    (
        "step.place.outside.one",
        "step.place.outside.few",
        "step.place.outside.many",
        "step.place.outside.other",
    ),
    (
        "step.places.one",
        "step.places.few",
        "step.places.many",
        "step.places.other",
    ),
    (
        "step.round.one",
        "step.round.few",
        "step.round.many",
        "step.round.other",
    ),
    (
        "step.stay.one",
        "step.stay.few",
        "step.stay.many",
        "step.stay.other",
    ),
    (
        "summary.findings.one",
        "summary.findings.few",
        "summary.findings.many",
        "summary.findings.other",
    ),
    (
        "summary.hints.one",
        "summary.hints.few",
        "summary.hints.many",
        "summary.hints.other",
    ),
];

/// The text `id`.
pub fn t(id: &'static str) -> &'static str {
    CATALOGS.text(language(), id)
}

/// The label of a button or an entry as the panel shows it. The labels of `plugin.json` are the
/// English ones: SolidCraft 0.75.0 refuses every call of a plugin whose `ui-provider.describe`
/// differs from them (CamCraftLabs#1514), so a text that names a button names it by this English
/// label in every language (CamCraftLabs#1533).
pub fn label(id: &'static str) -> &'static str {
    CATALOGS.text("en", id)
}

/// The text `id` with its `{name}` placeholders filled from `args`.
pub fn tf(id: &'static str, args: &[(&str, &dyn Display)]) -> String {
    fill(t(id), args)
}

/// The text for the number `n`, `one` or `other`, with `{n}` and `args` filled: the form of the
/// language when its catalog holds it (`findings::plural`, CamCraftLabs#1107), else one or other.
pub fn tn(
    (one, other): (&'static str, &'static str),
    n: usize,
    args: &[(&str, &dyn Display)],
) -> String {
    let row = COUNTED.iter().find(|row| row.3 == other);
    let forms = row.map_or((one, other, other, other), |r| (one, r.1, r.2, other));
    let mut all: Vec<(&str, &dyn Display)> = vec![("n", &n)];
    all.extend_from_slice(args);
    tf(
        plugin_panel::plural::pick(&CATALOGS, language(), n, forms),
        &all,
    )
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
    use super::{CATALOGS, COUNTED};

    /// Every English pair that counts has its few and many ids in the table: a counting text
    /// that is not here would show one form for every number in a language that needs the forms
    /// (CamCraftLabs#1107).
    #[test]
    fn every_counted_pair_is_in_the_forms_table() {
        let missing: Vec<&str> = CATALOGS
            .english
            .iter()
            .filter(|(id, _)| {
                let Some(base) = id.strip_suffix(".one") else {
                    return false;
                };
                let other = format!("{base}.other");
                CATALOGS.english.iter().any(|(key, _)| *key == other)
                    && !COUNTED.iter().any(|row| row.0 == *id)
            })
            .map(|(id, _)| *id)
            .collect();
        assert!(missing.is_empty(), "{missing:?}");
    }
}
