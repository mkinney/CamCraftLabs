//! The plugin's texts by id, in the user's language (CamCraftLabs#711), as the Moldability
//! plugin's. English (text/en.rs) is the catalog every language falls back to; every other language
//! is a folder of `locales/`, which build.rs makes into a table (CamCraftLabs#1106), and a text
//! that it does not have stays English. The tests (tests/text.rs) refuse a text written in the
//! code and an id that the catalog does not have; tests/translations.rs and tests/text_de.rs hold
//! a translation to English's limits.
//!
//! Not from here: the text of a finding, a verdict, a hole fix or a material, which the
//! `machinability` crate makes for the command-line tool and the web page too (its own catalog,
//! `machinability::text`, has those of the shape checks), and the lines for SolidCraft's log.
//! Provenance: our own code.

use plugin_panel::plural;
use plugin_panel::text::{Catalogs, fill};
use std::fmt::Display;

mod en;
mod names;
pub use names::{LANGUAGES, NOT_IN_PANEL, language_choices};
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
    english: en::ENTRIES,
    others: locales::OTHERS,
};

/// The user's language, the same as that of the finding texts. SolidCraft's plugin API does not
/// give the window's, so the user chooses it in the Settings (CamCraftLabs#1504): the component
/// reads the chosen tag from the user storage and runs the call inside
/// `machinability::text::with_language`, which sets this for the plugin's texts and the findings'
/// at once.
pub fn language() -> &'static str {
    machinability::text::language()
}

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
    fill(&plural::counted(language(), id, t(id), args), args)
}

/// The texts that count of this plugin, each as `(one, few, many, other)`. The `few` and `many`
/// ids are only in the catalogs of the languages whose counts need them (CamCraftLabs#1106);
/// tests/translations.rs refuses a counted English pair that is not here.
const COUNTED: &[(&str, &str, &str, &str)] = &[
    (
        "corner.narrow.one",
        "corner.narrow.few",
        "corner.narrow.many",
        "corner.narrow.other",
    ),
    (
        "corner.solidcraft.one",
        "corner.solidcraft.few",
        "corner.solidcraft.many",
        "corner.solidcraft.other",
    ),
    (
        "fix.rounded.one",
        "fix.rounded.few",
        "fix.rounded.many",
        "fix.rounded.other",
    ),
    (
        "fix.rounded_some.one",
        "fix.rounded_some.few",
        "fix.rounded_some.many",
        "fix.rounded_some.other",
    ),
    (
        "relieve.done.one",
        "relieve.done.few",
        "relieve.done.many",
        "relieve.done.other",
    ),
    (
        "relieve.left.one",
        "relieve.left.few",
        "relieve.left.many",
        "relieve.left.other",
    ),
    (
        "requirement.all.one",
        "requirement.all.few",
        "requirement.all.many",
        "requirement.all.other",
    ),
    (
        "requirement.rule.one",
        "requirement.rule.few",
        "requirement.rule.many",
        "requirement.rule.other",
    ),
    (
        "requirement.severity.one",
        "requirement.severity.few",
        "requirement.severity.many",
        "requirement.severity.other",
    ),
    (
        "requirement.setups.one",
        "requirement.setups.few",
        "requirement.setups.many",
        "requirement.setups.other",
    ),
    (
        "row.places.one",
        "row.places.few",
        "row.places.many",
        "row.places.other",
    ),
    (
        "step.place.corner.one",
        "step.place.corner.few",
        "step.place.corner.many",
        "step.place.corner.other",
    ),
    (
        "step.place.hole.one",
        "step.place.hole.few",
        "step.place.hole.many",
        "step.place.hole.other",
    ),
    (
        "step.left.one",
        "step.left.few",
        "step.left.many",
        "step.left.other",
    ),
    (
        "step.place.pocket.one",
        "step.place.pocket.few",
        "step.place.pocket.many",
        "step.place.pocket.other",
    ),
    (
        "step.place.slot.one",
        "step.place.slot.few",
        "step.place.slot.many",
        "step.place.slot.other",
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
];

/// The text for the number `n`, in the form of the language when its catalog holds it, with
/// `{n}` and `args` filled. A language that needs more than these two forms has its rule in
/// `findings::plural`.
pub fn tn(
    (one, other): (&'static str, &'static str),
    n: usize,
    args: &[(&str, &dyn Display)],
) -> String {
    let mut all: Vec<(&str, &dyn Display)> = vec![("n", &n)];
    all.extend_from_slice(args);
    let row = COUNTED.iter().find(|row| row.3 == other);
    let forms = row.map_or((one, other, other, other), |r| (one, r.1, r.2, other));
    let id = plural::pick(&CATALOGS, language(), n, forms);
    tf(id, &all)
}

/// The text for a list of `n` things that `args` names one by one: one thing has `one`, and more
/// are plural in every language, 21 too (Russian `21 замечание`, but `замечания 1, 2, ...`).
pub fn tlist(
    (one, other): (&'static str, &'static str),
    n: usize,
    args: &[(&str, &dyn Display)],
) -> String {
    let mut all: Vec<(&str, &dyn Display)> = vec![("n", &n)];
    all.extend_from_slice(args);
    let one_thing = plural::is_one(language(), n);
    tf(if one_thing { one } else { other }, &all)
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
    /// (CamCraftLabs#1106).
    #[test]
    fn every_counted_pair_is_in_the_forms_table() {
        for (id, _) in CATALOGS.english {
            let Some(base) = id.strip_suffix(".one") else {
                continue;
            };
            let other = format!("{base}.other");
            let paired = CATALOGS
                .english
                .iter()
                .any(|(key, _)| *key == other.as_str());
            if !paired {
                continue;
            }
            assert!(
                COUNTED
                    .iter()
                    .any(|row| *row.0 == **id && row.3 == other.as_str()),
                "`{id}` counts but is not in COUNTED"
            );
        }
    }
}
