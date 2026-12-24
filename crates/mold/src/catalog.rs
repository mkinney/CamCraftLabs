//! The texts of the mold findings by id, in the user's language (CamCraftLabs#711), on the lookup
//! that the plugins' own catalogs use (`findings::catalog`). English is catalog/en.rs. Another
//! language is a file locales/<tag>.json (CamCraftLabs#1107), which build.rs collects; it holds the
//! texts of the data files too, and a text that it does not have stays English. scripts/plugin-text/translate.py
//! makes and checks these files. (`text` is the check of molded lettering.)
//!
//! The texts of the checks move here a file at a time: tests/catalog.rs lists the files whose
//! texts are still in the code, and refuses a text in the code of every other file.
//! Provenance: our own code.

use crate::hit::{face_list, p3};
use findings::catalog::{Catalogs, fill};
use findings::{Confidence, Suggestion};
use machinability::geom::V;
pub(crate) use machinability::text::{f0, f1, f2, sentences};
use std::fmt::Display;

mod en;
mod order;
mod locales {
    include!(concat!(env!("OUT_DIR"), "/locales.rs"));
}

pub const CATALOGS: Catalogs = Catalogs {
    english: en::ENTRIES,
    others: locales::LOCALES,
};

/// The languages of locales/, as (tag, the language's own name): what a page offers.
pub const LANGUAGES: &[(&str, &str)] = locales::LANGUAGES;

/// The text `id` with its `{name}` placeholders filled from `args`; [`tr`] is the short form. The
/// language is the one of the machinability texts, so that a report is in one language.
pub fn tf(id: &'static str, args: &[(&str, &dyn Display)]) -> String {
    fill(t(id), args)
}

/// The text `id`, which has no placeholder.
pub fn t(id: &'static str) -> &'static str {
    CATALOGS.text(machinability::text::language(), id)
}

/// `tr!("boss.wall.measure", t = f2(t))`: the text with its placeholders filled.
macro_rules! tr {
    ($id:expr $(, $name:ident = $value:expr)* $(,)?) => {
        $crate::catalog::tf($id, &[$((stringify!($name), &$value)),*])
    };
}
pub(crate) use tr;

/// `faces F3, F4 near (1.0, 2.0, 0.0)`.
pub(crate) fn faces_near(faces: &[usize], at: V) -> String {
    tr!("place.faces", faces = face_list(faces), at = p3(at))
}

/// `rib faces F3, F4 on face F1 near (1.0, 2.0, 0.0)`.
pub(crate) fn rib_place(faces: &[usize], base: usize, at: V) -> String {
    tr!(
        "place.rib",
        faces = face_list(faces),
        base = base,
        at = p3(at)
    )
}

/// The fix that adds draft to `deg` degrees, with the SolidCraft step that does it.
pub(crate) fn draft_fix(deg: f64, step: &serde_json::Value) -> String {
    tr!("draft.fix", deg = deg) + &tr!("draft.step", step = step)
}

/// The fix without its SolidCraft step, which is for a script or an agent: what a person reads.
pub fn without_step(fix: &str) -> &str {
    let mark = tr!("draft.step", step = "");
    fix.split_once(mark.trim_end())
        .map_or(fix, |(sentence, _)| sentence)
}

/// A fix that is sure to work, and what it costs.
pub(crate) fn sure(fix: String, trade_off: String) -> Suggestion {
    Suggestion {
        fix,
        trade_off,
        confidence: Confidence::Sure,
    }
}
