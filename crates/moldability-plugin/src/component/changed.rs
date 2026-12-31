//! The `design.changed` listener's run, and the user's step into and out of the workspace
//! (CamCraftLabs#566, #1498). Split from component.rs to keep each file short.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.75.0.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::ui_v2 as ui;
use super::drawn::{draw_over, first, last_check, mold_over, status_over};
use super::{fingerprint, lists, stored, token};
use crate::options::PANEL;
use crate::stale::{self, Page};
use serde_json::{Value, json};

/// The user leaves the plugin's workspace: the panel goes with it, so that it does not take half of the
/// column of another plugin's workspace (CamCraftLabs#1498). A press in the ribbon shows it again.
pub(super) fn leave() -> Result<Value, PluginError> {
    ui::show_panel(PANEL, false)?;
    Ok(json!({"shown": false}))
}

/// The `design.changed` listener: the panel says when its check is out of date (stale.rs), and its
/// answer and steps go away until the checked shape is back. It is read-only with a small budget,
/// so it does not check again by itself. A panel that no entry ever drew says how to start.
pub(super) fn changed(params: &Value) -> Result<Value, PluginError> {
    let now = match machinability_plugin::options::event_design(params) {
        Some(d) => d,
        None => token()?,
    };
    let last = last_check()?;
    // Only here: the listener may not show a panel that the user closed (CamCraftLabs#1498).
    let entered = params.get("workspace").is_some();
    if entered {
        ui::show_panel(PANEL, true)?;
    }
    // A design without a check of its own names the settings that the next check will take, also when it
    // opens while the workspace stays open (CamCraftLabs#1515, the fourth window test's row 7).
    let values = || stored("settings");
    let clears = entered && !lists::kept()?;
    let (reply, page) = stale::heard(last.as_ref(), &now, clears, values, fingerprint)?;
    let Page::Over(shown) = page else {
        return first(&now, entered).map(|()| reply);
    };
    if let Some(shown) = shown {
        // No note: this entry is read-only. `shown_over` counts its texts instead.
        let mut cells = status_over(&shown.status, last.as_ref())?;
        cells.extend(shown.cells);
        cells.extend(mold_over(shown.mold)?);
        draw_over(cells)?;
    }
    // One rule (CamCraftLabs#1597): the design without a current check shows only the "not
    // checked" state, also in the tabs the second listener draws; it does not wait for it when
    // the page is short enough for this run's fuel, as the step into the workspace is.
    if !entered && stale::unchecked(last.as_ref(), &now) && lists::short_counts()? {
        lists::draw(&now, false)?;
    }
    // The other listener does it for an open workspace (component/lists.rs).
    if entered {
        lists::draw(&now, true)?;
    }
    Ok(reply)
}
