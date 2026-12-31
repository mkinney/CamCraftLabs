//! The panel while another design than the checked one is open, and the workspace stays open
//! (CamCraftLabs#1515, the fourth window test's row 7): the check goes grey as on a changed design, and the
//! tab Fix names the settings that **Check part** will take. A second listener has the tabs All and Pour
//! (lists.rs).
//! Provenance: our own code.

use super::{Last, Shown, changed};
use crate::layout::LAYOUT;
use crate::steps;
use crate::text::t;
use machinability_plugin::rated;
use plugin_panel::switch;
use serde_json::{Value, json};

/// The most rows that the tab Fix has without a check. The settings can change while the other design is
/// open, so each writer over the tab empties this many rows and does not count what stood there.
pub const FIRST_ROWS: usize = 18;

/// What the `design.changed` listener does to the panel.
#[derive(Debug, Clone, PartialEq)]
pub enum Page {
    /// The whole page of a design without a check (component/drawn.rs `first`). It writes over the tabs
    /// All and Pour, which nothing gives back, so it is never drawn over the panel of a check.
    First,
    /// These rows over the panel; `None` leaves it as it is.
    Over(Option<Shown>),
}

/// The listener's reply and page on the design `now`, which the user entered the workspace on or not; the
/// step in `clears` the panel when the tables of its check are not kept (component/lists.rs).
/// `values` reads the stored dialog values, and is called only when the page names them.
pub fn heard<E>(
    last: Option<&Last>,
    now: &Value,
    clears: bool,
    values: impl FnOnce() -> Result<Option<Value>, E>,
    fingerprint: impl FnOnce() -> Option<String>,
) -> Result<(Value, Page), E> {
    if !unchecked(last, now) {
        let (reply, shown) = changed(last, now, fingerprint);
        return Ok((reply, Page::Over(shown)));
    }
    let page = match last.filter(|_| !clears) {
        Some(last) => Page::Over(other(last, now, values()?.as_ref())),
        None => Page::First,
    };
    Ok((json!({"checked": false}), page))
}

/// Whether the open design has no check of its own: no record at all, or the record of another design.
pub fn unchecked(last: Option<&Last>, now: &Value) -> bool {
    last.is_none_or(|l| !l.is_of_design(now))
}

/// Whether a press of the button `entry` needs a check: each one that can be grey does.
pub fn needs_check(entry: &str) -> bool {
    switch::switched(&LAYOUT).any(|e| e == entry)
}

/// The line of a press that needs a check on the design `now` names, which has the shape `shape`; `None` when
/// `last` is the check of just that design as it is now (CamCraftLabs#1597). A design of the same shape is
/// not enough: its panel says that it was not checked.
pub fn refused(last: Option<&Last>, now: &Value, shape: Option<&str>) -> Option<String> {
    match last {
        None => Some(t("status.not_checked_yet").into()),
        Some(l) if !l.is_of_design(now) => Some(t("step.press").into()),
        Some(l) if !l.is_of_shape(shape) => Some(l.pressed(now, shape)),
        Some(_) => None,
    }
}

/// What the panel of the check `last` shows on another design, `now`, with the stored dialog `values`;
/// `None` on the checked design, and when no design is named.
pub fn other(last: &Last, now: &Value, values: Option<&Value>) -> Option<Shown> {
    if last.is_of_design(now) {
        return None;
    }
    rated::design_id(now)?;
    let (top, lines) = steps::first(values);
    let mut rows = steps::broken(&lines);
    rows.truncate(FIRST_ROWS);
    let why = t("status.other_design");
    Some(Shown {
        status: why.into(),
        cells: last.replaced(&top, &rows, t("step.press")),
        mold: Some(why),
    })
}
