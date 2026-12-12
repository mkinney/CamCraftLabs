//! The panel the work folder keeps for a design (list.rs `model_file`), as a read gives it, and
//! what a panel fix button takes from it (CamCraftLabs#309, reviews of PRs #354 and #357): a
//! file that is not there is no panel; a file that is there but does not read says to rate
//! again, on a click and on a fix, and a fix never falls back to a wider pick because of it.
//! In SolidCraft 0.60.2 any other read error fails the whole run with the host's own message
//! (the host records it and refuses every later call), so `Read::Failed` only shows on a host
//! that does not do that.
//! Provenance: our own code; the read error is SolidCraft 0.60.2's `files.read-file`
//! (`crates/craft-plugin-wasm/src/native.rs`, Apache-2.0): `invalid-input` on `path` with
//! "no such file" when nothing is there.

use crate::list::{Model, Saved};
use machinability::fix::Pick;

/// What a work-folder read gave: the bytes, or the error.
#[derive(Debug, Clone, PartialEq)]
pub enum Read {
    Bytes(Vec<u8>),
    /// Nothing is there (SolidCraft's `invalid-input` on `path`).
    Missing,
    /// Any other error, in words for the status line.
    Failed(String),
}

/// The read error SolidCraft 0.60.2 gives when the file is not there.
pub fn is_missing(field: &str, reason: &str) -> bool {
    field == "path" && reason == "no such file"
}

/// The saved panel: `Ok(None)` when there is none (no file, or an emptied one), `Err` with a
/// sentence for the status line when the file is there but cannot be read or does not read.
pub fn panel(read: Read) -> Result<Option<Saved>, String> {
    match read {
        Read::Bytes(bytes) => crate::list::parse_saved(&bytes),
        Read::Missing => Ok(None),
        Read::Failed(why) => Err(format!(
            "The panel's saved list cannot be read ({}): press Rate again.",
            without_full_stop(&why)
        )),
    }
}

/// `text` without its one closing full stop; an ellipsis (`fix::clip`) stays as it is.
fn without_full_stop(text: &str) -> &str {
    if text.ends_with("...") {
        return text;
    }
    text.strip_suffix('.').unwrap_or(text)
}

/// What a panel fix button does with the chosen row.
#[derive(Debug, Clone, PartialEq)]
pub enum Button {
    /// Fix these findings.
    Take(Pick),
    /// Change nothing; the status line says this sentence.
    Refuse(String),
}

/// What a fix button takes for the chosen `row`, from the saved panel `panel` gave. A saved
/// panel that does not read refuses with its sentence, so that a group row never falls back to
/// `Pick::Like`, whose key is wider than the group (fix.rs `row_pick`); only **Fix chosen** on a
/// single place still works, because its pick (that one finding) needs no list. `Err` for a row
/// that is not a finding of the panel.
pub fn button(
    row: &str,
    like: bool,
    saved: Result<Option<&Model>, &str>,
) -> Result<Button, String> {
    match saved {
        Err(text) => Ok(match place_pick(row).filter(|_| !like) {
            Some(pick) => Button::Take(pick),
            None => Button::Refuse(text.to_string()),
        }),
        Ok(model) => crate::fix::row_pick(row, like, model).map(Button::Take),
    }
}

/// The status after a click on a place row of a panel that does not read: **Fix chosen** still
/// rounds it if it is a sharp corner (reviews of PRs #410 and #413). With no list the row id
/// does not say the rule, and the fix (`fix::plan`) refuses a place of any other rule, so the
/// sentence says the condition. A fixed sentence that fits the status rows whole; the read
/// error itself is in the click's reply and in the status of any other row.
pub const PLACE_STILL_FIXES: &str = "Fix chosen still rounds this place if it is a sharp corner. For the whole list, press Rate again: the saved list does not read.";

/// The status after a click on `row` when the saved panel does not read (`text`, from
/// [`panel`]): on a place row [`PLACE_STILL_FIXES`], since [`button`] takes that one finding
/// without the list (and the fix rounds it only if it is a sharp corner); on any other row
/// `text`.
pub fn click_status(row: &str, text: &str) -> String {
    match place_pick(row) {
        Some(_) => PLACE_STILL_FIXES.to_string(),
        None => text.to_string(),
    }
}

/// The pick of **Fix chosen** on `row` when it is the row of one place: the pick that
/// `fix::row_pick` gives it with no list (that one finding); `None` for any other row.
fn place_pick(row: &str) -> Option<Pick> {
    match crate::fix::row_pick(row, false, None) {
        Ok(pick @ Pick::Numbers(_)) => Some(pick),
        _ => None,
    }
}
