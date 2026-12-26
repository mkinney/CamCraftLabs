//! The English texts of the machinability findings: the catalog that every other language falls
//! back to (text.rs; CamCraftLabs#711). One line for each text, sorted by id. `{name}` is replaced
//! by a value and must stay in a translation; it may move. `.one` is the text for exactly one and
//! `.other` the one for every other number. `D8` is a diameter and `R3` a radius, in mm.
//!
//! The ids end alike: `.what` is the problem (it follows the rule's title and a colon, so it starts
//! with a small letter), `.measure` the measured value, `.limit` what it is compared with, and
//! `.why` a sentence after the rule's reason.
//!
//! The texts are in three files by the first letter of their id, to keep each file short, and the
//! Make it page has a file of its own (CamCraftLabs#1295).
//! Provenance: our own wording.

use findings::catalog::{Entries, count, join};

mod a_to_f;
mod g_to_r;
mod s_to_z;
mod worksheet;

const PARTS: &[Entries] = &[
    a_to_f::ENTRIES,
    g_to_r::ENTRIES,
    s_to_z::ENTRIES,
    worksheet::ENTRIES,
];
static ALL: [(&str, &str); count(PARTS)] = join(PARTS);
pub const ENTRIES: Entries = &ALL;
