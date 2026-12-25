//! The texts of the findings by id, in the user's language (CamCraftLabs#711), on the lookup that
//! the plugins' own catalogs use (`findings::catalog`). English is text/en.rs; every other language
//! is a folder of `locales/`, which build.rs makes into a table (CamCraftLabs#1106), and a text
//! that it does not have stays English.
//!
//! tests/text.rs refuses a text in the code of this crate; tests/translations.rs compares each
//! language with the English.
//! Provenance: our own code.

use findings::catalog::{Catalogs, fill};
use findings::plural;
use std::cell::Cell;
use std::fmt::Display;

mod en;
mod locales {
    include!(concat!(env!("OUT_DIR"), "/locales.rs"));
}

pub const CATALOGS: Catalogs = Catalogs {
    english: en::ENTRIES,
    others: locales::OTHERS,
};

thread_local! {
    static LANGUAGE: Cell<&'static str> = const { Cell::new("en") };
}

/// The user's language: the tag of its catalog, English outside [`with_language`]. This is the
/// one place of this crate to read it from.
pub fn language() -> &'static str {
    LANGUAGE.get()
}

/// The full stop of the user's language, for a sentence that the code ends.
pub fn full_stop() -> char {
    findings::catalog::full_stop(language())
}

/// Runs `f` with the texts in `language` (`de`, `de-CH`, `zh_CN`), or in English when no catalog
/// serves it. The language before it comes back when `f` ends, in a panic too. It holds for this
/// thread only. The web page gives a language; SolidCraft's plugin API does not say it yet.
pub fn with_language<T>(language: &str, f: impl FnOnce() -> T) -> T {
    struct Back(&'static str);
    impl Drop for Back {
        fn drop(&mut self) {
            LANGUAGE.set(self.0);
        }
    }
    let _back = Back(LANGUAGE.replace(CATALOGS.tag(language)));
    f()
}

/// The text `id` with its `{name}` placeholders filled from `args`; [`tr`] is the short form.
pub fn tf(id: &'static str, args: &[(&str, &dyn Display)]) -> String {
    fill(&plural::counted(language(), id, t(id), args), args)
}

/// The text `id` as it is, for one without placeholders that must be `'static`.
pub fn t(id: &'static str) -> &'static str {
    CATALOGS.text(language(), id)
}

/// `tr!("wall.what", face = id, t = f2(t))`: the text with its placeholders filled.
macro_rules! tr {
    ($id:expr $(, $name:ident = $value:expr)* $(,)?) => {
        $crate::text::tf($id, &[$((stringify!($name), &$value)),*])
    };
}
pub(crate) use tr;

/// The texts that count of this crate, each as `(one, few, many, other)`. The `few` and `many`
/// ids are only in the catalogs of the languages whose counts need them (CamCraftLabs#1106);
/// tests/translations.rs refuses a counted English pair that is not here.
const COUNTED: &[(&str, &str, &str, &str)] = &[
    (
        "coolant.features.one",
        "coolant.features.few",
        "coolant.features.many",
        "coolant.features.other",
    ),
    (
        "draft.faces.one",
        "draft.faces.few",
        "draft.faces.many",
        "draft.faces.other",
    ),
    (
        "draft.sides.one",
        "draft.sides.few",
        "draft.sides.many",
        "draft.sides.other",
    ),
    ("faces.one", "faces.few", "faces.many", "faces.other"),
    (
        "finish.bores.one",
        "finish.bores.few",
        "finish.bores.many",
        "finish.bores.other",
    ),
    (
        "finish.flats.one",
        "finish.flats.few",
        "finish.flats.many",
        "finish.flats.other",
    ),
    (
        "finish.shaped.one",
        "finish.shaped.few",
        "finish.shaped.many",
        "finish.shaped.other",
    ),
    (
        "harden.blind.what.one",
        "harden.blind.what.few",
        "harden.blind.what.many",
        "harden.blind.what.other",
    ),
    (
        "harden.edge.what.one",
        "harden.edge.what.few",
        "harden.edge.what.many",
        "harden.edge.what.other",
    ),
    (
        "harden.section.what.one",
        "harden.section.what.few",
        "harden.section.what.many",
        "harden.section.what.other",
    ),
    (
        "picture.closeup.one",
        "picture.closeup.few",
        "picture.closeup.many",
        "picture.closeup.other",
    ),
    (
        "picture.part.one",
        "picture.part.few",
        "picture.part.many",
        "picture.part.other",
    ),
    (
        "problems.in.one",
        "problems.in.few",
        "problems.in.many",
        "problems.in.other",
    ),
    (
        "problems.place.one",
        "problems.place.few",
        "problems.place.many",
        "problems.place.other",
    ),
    (
        "report.faces.one",
        "report.faces.few",
        "report.faces.many",
        "report.faces.other",
    ),
    (
        "report.setups.one",
        "report.setups.few",
        "report.setups.many",
        "report.setups.other",
    ),
    (
        "setups.sides.one",
        "setups.sides.few",
        "setups.sides.many",
        "setups.sides.other",
    ),
    (
        "sheet.corner.sharp.what.one",
        "sheet.corner.sharp.what.few",
        "sheet.corner.sharp.what.many",
        "sheet.corner.sharp.what.other",
    ),
    (
        "sheet.corner.what.one",
        "sheet.corner.what.few",
        "sheet.corner.what.many",
        "sheet.corner.what.other",
    ),
    (
        "sheet.measure.one",
        "sheet.measure.few",
        "sheet.measure.many",
        "sheet.measure.other",
    ),
    (
        "sheet.what.one",
        "sheet.what.few",
        "sheet.what.many",
        "sheet.what.other",
    ),
    (
        "summary.checks.one",
        "summary.checks.few",
        "summary.checks.many",
        "summary.checks.other",
    ),
    (
        "summary.setups.one",
        "summary.setups.few",
        "summary.setups.many",
        "summary.setups.other",
    ),
    (
        "tapped.holes.one",
        "tapped.holes.few",
        "tapped.holes.many",
        "tapped.holes.other",
    ),
];

/// The id of the text for the number `n`: the form of the language when its catalog holds it
/// (`findings::plural`), else the `one` or `other` id of the caller. For a text that shows a list
/// and not the number, see [`faces`].
pub(crate) fn one_or(n: usize, one: &'static str, other: &'static str) -> &'static str {
    let row = COUNTED.iter().find(|row| row.3 == other);
    let forms = row.map_or((one, other, other, other), |r| (one, r.1, r.2, other));
    plural::pick(&CATALOGS, language(), n, forms)
}

/// `face 3` or `faces 3, 4`. The text shows the list and not its length, so 21 faces are plural
/// here in every language: Russian says `21 грань`, but `грани 1, 2, ...`.
pub(crate) fn faces(ids: &[String]) -> String {
    let id = if plural::is_one(language(), ids.len()) {
        "faces.one"
    } else {
        "faces.other"
    };
    tr!(id, faces = ids.join(", "))
}

/// `faces 3, 4 near (1.0, 2.0, 0.0)`, and `faces 3 near ...` for one face of a list.
pub(crate) fn faces_near(list: &str, at: &str) -> String {
    tr!(
        "place.near",
        thing = tr!("faces.other", faces = list),
        at = at
    )
}

/// `face 3 near (1.0, 2.0, 0.0)`.
pub(crate) fn face_near(id: usize, at: &str) -> String {
    tr!("place.near", thing = tr!("faces.one", faces = id), at = at)
}

/// The sentences that are there, with a space between them.
pub fn sentences(all: &[String]) -> String {
    let there: Vec<&str> = all
        .iter()
        .map(String::as_str)
        .filter(|s| !s.is_empty())
        .collect();
    there.join(" ")
}

/// A number with no decimals.
pub fn f0(x: f64) -> String {
    format!("{x:.0}")
}

/// A number with one decimal.
pub fn f1(x: f64) -> String {
    format!("{x:.1}")
}

/// A number with two decimals.
pub fn f2(x: f64) -> String {
    format!("{x:.2}")
}

#[cfg(test)]
#[path = "text_tests.rs"]
mod tests;
