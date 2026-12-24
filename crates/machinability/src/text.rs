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

/// The id of the text for the number `n`. A language that needs more than these two forms has its
/// rule in `findings::plural`.
pub(crate) fn one_or(n: usize, one: &'static str, other: &'static str) -> &'static str {
    if plural::is_one(language(), n) {
        one
    } else {
        other
    }
}

/// `face 3` or `faces 3, 4`.
pub(crate) fn faces(ids: &[String]) -> String {
    let id = one_or(ids.len(), "faces.one", "faces.other");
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
