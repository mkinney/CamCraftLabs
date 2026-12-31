//! The `design.changed` listener's run, and the user's step into and out of the workspace
//! (CamCraftLabs#566, #1498). Split from component.rs to keep each file short.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.75.0.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::ui_v2 as ui;
use super::drawn::{draw_over, first, last_check, mold_over, own_rows, status_over};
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
    // SolidCraft keeps a panel for each open design, so the step into the workspace clears this design's
    // alone, and that of the check stays whole (CamCraftLabs#1597).
    let (reply, page) = stale::heard(last.as_ref(), &now, entered, values, fingerprint)?;
    let Page::Over(shown) = page else {
        return first(&now, entered).map(|()| reply);
    };
    if let Some(shown) = shown {
        // No note: this entry is read-only. `shown_over` counts its texts instead.
        let mut cells = status_over(&shown.status, last.as_ref())?;
        if stale::unchecked(last.as_ref(), &now) {
            // The other listener draws the tab Mold then, and turns every button off: this one has little fuel
            // left for the rows of an earlier check of this design (CamCraftLabs#1597).
            let own = |(path, _): &(String, _)| !path.starts_with("/on/");
            cells.extend(shown.cells.into_iter().filter(own));
            plugin_panel::unchecked::under(&mut cells, own_rows(&now)?);
        } else {
            cells.extend(shown.cells);
            cells.extend(mold_over(shown.mold)?);
        }
        draw_over(cells)?;
    }
    // The other listener does it for an open workspace (component/lists.rs).
    if entered {
        lists::draw(&now, true)?;
    }
    Ok(reply)
}
