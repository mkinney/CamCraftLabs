//! The texts of the findings by id, in the user's language (CamCraftLabs#711), on the lookup that
//! the plugins' own catalogs use (`findings::catalog`). English (text/en.rs) is the only catalog
//! so far; a new language is one more file like it and one more line in [`CATALOGS`], and a text
//! that it does not have yet stays English.
//!
//! The texts of the checks move here a file at a time: tests/text.rs lists the files whose texts
//! are still in the code, and refuses a text in the code of every other file.
//! Provenance: our own code.

use findings::catalog::{Catalogs, fill};
use std::fmt::Display;

mod en;

pub const CATALOGS: Catalogs = Catalogs {
    english: en::ENTRIES,
    others: &[],
};

/// The user's language. No caller has one to give yet (SolidCraft's plugin API does not say it),
/// so it is English. This is the one place of this crate to read it from.
pub fn language() -> &'static str {
    "en"
}

/// The text `id` with its `{name}` placeholders filled from `args`; [`tr`] is the short form.
pub fn tf(id: &'static str, args: &[(&str, &dyn Display)]) -> String {
    fill(CATALOGS.text(language(), id), args)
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

/// The id of the text for the number `n`. Two forms are enough for English; a language with more
/// needs its rule here before its catalog.
pub(crate) fn one_or(n: usize, one: &'static str, other: &'static str) -> &'static str {
    if n == 1 { one } else { other }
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
