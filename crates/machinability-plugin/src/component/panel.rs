//! The panel's declarations for SolidCraft's `ui-provider.describe`, from the one definition in
//! report.rs (the same as `runtime.ui` in plugin.json). The WIT copy of the layout is the
//! `plugin-panel` crate's, shared with the moldability plugin (CamCraftLabs#575). Split from
//! component.rs to keep each file short. Provenance: our own code against SolidCraft's WIT
//! (Apache-2.0), v0.60.2.

use super::Plugin;
use super::craft::plugin::types::PluginError;
use super::craft::plugin::ui::{
    ButtonSpec, Column, Declarations, DockZone, Layout, Node, PanelSpec, SelectionMode, Tab,
    TableSpec, UiEvent, Widget,
};
use crate::report;

plugin_panel::wit_ui!();

impl super::exports::craft::plugin::ui_provider::Guest for Plugin {
    /// The same panel as `runtime.ui` in plugin.json, from the one definition in report.rs.
    fn describe() -> Declarations {
        declarations(
            crate::options::PANEL,
            report::PANEL_TITLE,
            &report::LAYOUT,
            plugin_panel::text::as_written,
        )
    }

    fn on_event(_event: UiEvent) -> Result<(), PluginError> {
        Ok(())
    }

    fn on_enter(_workspace: String) -> Result<(), PluginError> {
        Ok(())
    }

    fn on_exit(_workspace: String) -> Result<(), PluginError> {
        Ok(())
    }
}
