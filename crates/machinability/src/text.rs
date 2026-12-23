//! The texts of the findings by id, in the user's language (CamCraftLabs#711), on the lookup that
//! the plugins' own catalogs use (`findings::catalog`). English is text/en.rs. Another language is
//! a file locales/<tag>.json, which build.rs collects; a text that it does not have stays English.
//! The files hold only the texts that a mold report also shows ([`MOLD_SHARED`],
//! CamCraftLabs#1107): the machinability findings themselves are not translated yet.
//!
//! tests/text.rs refuses a text in the code of this crate.
//! Provenance: our own code.

use findings::catalog::{Catalogs, fill};
use std::cell::Cell;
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

/// The texts that the mold tool shows too, by their ids or by the first word of their ids: the cards,
/// the pictures, the places, the count of problems and the errors of the part readers.
pub const MOLD_SHARED: &[&str] = &[
    "card",
    "data.brep",
    "data.file",
    "data.own_file",
    "faces",
    "picture",
    "place.near",
    "problems",
    "reader",
    "severity",
    "solidcraft",
    "view",
];

thread_local! {
    static LANGUAGE: Cell<&'static str> = const { Cell::new("en") };
}

/// The language of the texts: English until a caller sets one ([`set_language`]). This is the one
/// place to read it from, for the mold tool and the Moldability plugin too.
pub fn language() -> &'static str {
    LANGUAGE.get()
}

/// Sets the language of this thread's texts, for the web page of a tool (CamCraftLabs#1107). The
/// tag is one of the catalogs'; another one gives English texts. SolidCraft's plugin API does not
/// say a language yet, so no plugin calls this.
pub fn set_language(tag: &'static str) {
    LANGUAGE.set(tag);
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
