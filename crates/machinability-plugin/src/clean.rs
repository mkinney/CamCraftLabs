//! The panel's list for a rating with no findings (CamCraftLabs#337): the one-line headline "No
//! problems found." (the score and the setups show in the rating rows above it), a closed "What
//! was checked (17 checks)" row that a click opens to one row per check, and "Not checked" with
//! where the unchecked things are listed. The same words as the static page and the live page.
//! Provenance: our own layout of the machinability crate's `checks`.

use plugin_panel::Item;

/// The list's headline when the rating found nothing.
pub fn none_found() -> &'static str {
    machinability::summary::no_problems()
}
/// The row id of the closed list of the checks that ran: a click opens it, a second click closes
/// it (`list::clicked`).
pub const CHECKS_ROW: &str = "checks";
/// The id prefix of the rows of a sentence in the list (the headline, a check, "Not checked"),
/// which name no finding.
pub const INFO_ROW: &str = "none";

/// Whether `row` is a row of a sentence in the list ([`INFO_ROW`] and its line number): a click
/// on it selects nothing and changes nothing (CamCraftLabs#309 review of PR #352).
pub fn is_info_row(row: &str) -> bool {
    row.strip_prefix(INFO_ROW)
        .is_some_and(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()))
}

/// The clean rows: the headline, the checks row (and under it, when `view` has it open, one row per
/// check, indented) and "Not checked". A list saved before the checks were kept has no checks row.
/// What is `open` stands right under the headline: "No problems found." is not all there is to say
/// then (CamCraftLabs#1618).
pub fn items(checks: &[String], open: &[Item], view: &crate::list::View) -> Vec<Item> {
    let mut out = vec![Item::new(format!("{INFO_ROW}0"), none_found(), 0)];
    out.extend_from_slice(open);
    if !checks.is_empty() {
        let label = machinability::summary::checks_label(checks.len());
        out.push(Item::new(CHECKS_ROW, label, 0));
        if view.open.as_deref() == Some(CHECKS_ROW) {
            out.extend(checks.iter().enumerate().map(|(i, c)| {
                let id = format!("{INFO_ROW}{}", i + 1);
                Item::new(id, machinability::groups::capital(c), 1)
            }));
        }
    }
    // The last row: where the things that are not checked are listed (the page's notes).
    let last = format!("{INFO_ROW}{}", checks.len() + 1);
    out.push(Item::new(last, crate::text::t("list.not_checked"), 0));
    out
}
