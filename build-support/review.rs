//! Whether a catalog says that a native speaker has reviewed it (CamCraftLabs#1633): the `_note`
//! of every catalog file holds one of the two sentences below. review_table.rs reads the mark when
//! a plugin is built, and the tests of the catalogs include this file too, so the build and the
//! tests read the same words. Provenance: our own code.

/// The word of a catalog that no native speaker has reviewed it.
pub const NOT_REVIEWED: &str = "Not reviewed by a native speaker";
/// The word of a catalog that a native speaker has reviewed it.
pub const REVIEWED: &str = "Reviewed by a native speaker";

/// True when `note` says that a native speaker has reviewed the catalog, false when it says that
/// no one has; an error when it says neither, because a catalog must have a word on the review.
pub fn reviewed(note: &str) -> Result<bool, String> {
    if note.contains(NOT_REVIEWED) {
        Ok(false)
    } else if note.contains(REVIEWED) {
        Ok(true)
    } else {
        Err(format!(
            "the note holds neither `{NOT_REVIEWED}` nor `{REVIEWED}`: {note}"
        ))
    }
}
