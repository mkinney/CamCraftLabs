//! The panel's list for a rating with no findings (CamCraftLabs#337): the one-line headline "No
//! problems found." (the score and the setups show in the rating rows above it), a closed "What
//! was checked (17 checks)" row that a click opens to one row per check, and "Not checked" with
//! where the unchecked things are listed. The same words as the static page and the live page.
//! Provenance: our own layout of the machinability crate's `checks`.

use crate::panel::{self, WIDTH};

/// The list's headline when the rating found nothing.
pub const NONE_FOUND: &str = machinability::summary::NO_PROBLEMS;
/// The row id of the closed list of the checks that ran: a click opens it, a second click closes
/// it (`list::clicked`).
pub const CHECKS_ROW: &str = "checks";
/// The last row: where the things that are not checked are listed (the page's notes).
pub const NOT_CHECKED: &str = "Not checked: see docs/machinability.md, section Limits.";
/// The id prefix of the rows of a sentence in the list (the headline, a check, "Not checked"),
/// which name no finding.
pub const INFO_ROW: &str = "none";

/// Whether `row` is a row of a sentence in the list ([`INFO_ROW`] and its line number): a click
/// on it selects nothing and changes nothing (CamCraftLabs#309 review of PR #352).
pub fn is_info_row(row: &str) -> bool {
    row.strip_prefix(INFO_ROW)
        .is_some_and(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()))
}

/// Adds the clean rows with `add(id, text, indent)`: the headline, the checks row (and under it,
/// when `view` has it open, one row per check, indented) and "Not checked". A list saved before
/// the checks were kept has no checks row.
pub fn rows(checks: &[String], view: &crate::list::View, add: &mut dyn FnMut(&str, &str, i64)) {
    let mut info = 0;
    let mut sentence = |add: &mut dyn FnMut(&str, &str, i64), text: &str, indent: i64| {
        for t in panel::wrap(text, WIDTH) {
            add(&format!("{INFO_ROW}{info}"), &t, indent);
            info += 1;
        }
    };
    sentence(add, NONE_FOUND, 0);
    if !checks.is_empty() {
        add(
            CHECKS_ROW,
            &machinability::summary::checks_label(checks.len()),
            0,
        );
        if view.open.as_deref() == Some(CHECKS_ROW) {
            for c in checks {
                sentence(add, &machinability::groups::capital(c), 1);
            }
        }
    }
    sentence(add, NOT_CHECKED, 0);
}
