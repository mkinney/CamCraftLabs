//! The `design.changed` listener's run, and the user's step into and out of the workspace
//! (CamCraftLabs#566, #1498). Split from component.rs to keep each file short.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.75.0.

use super::craft::plugin::types::PluginError;
use super::craft::plugin::ui_v2 as ui;
use super::drawn::{draw_over, first, last_check, mold_over, status_over};
use super::{fingerprint, token};
use crate::options::PANEL;
use crate::stale;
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
    let (reply, shown) = stale::changed(last.as_ref(), &now, fingerprint);
    // No check yet, or the workspace opens on a design without one (CamCraftLabs#1498).
    let entered = params.get("workspace").is_some();
    let other = |l: &stale::Last| !l.is_of_design(&now);
    if entered {
        // Only here: the listener may not show a panel that the user closed.
        ui::show_panel(PANEL, true)?;
    }
    if last.as_ref().is_none_or(|l| entered && other(l)) {
        return first(&now, entered).map(|()| reply);
    }
    if let Some(shown) = shown {
        // No note: this entry is read-only. `shown_over` counts its texts instead.
        let mut cells = status_over(&shown.status, last.as_ref())?;
        cells.extend(shown.cells);
        cells.extend(mold_over(shown.mold)?);
        draw_over(cells)?;
    }
    Ok(reply)
}
