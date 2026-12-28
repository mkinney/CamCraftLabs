//! The panel's declarations for SolidCraft's `ui-provider.describe`, from the one definition in
//! report.rs (the same as `runtime.ui` in plugin.json). The WIT copy of the layout is the
//! `plugin-panel` crate's, shared with the moldability plugin (CamCraftLabs#575). Split from
//! component.rs to keep each file short. Provenance: our own code against SolidCraft's WIT
//! (Apache-2.0), v0.60.2.

use super::Plugin;
use super::craft::plugin::types::PluginError;
use super::craft::plugin::ui_v2::{
    BindableBool, ButtonSpec, Column, Declarations, DesignKind, DockZone, Layout, ListSpec, Node,
    PanelSpec, RibbonGroup, RibbonTab, SelectionMode, Tab, TableSpec, UiEvent, Widget,
    WorkspaceSpec,
};
use crate::report;

plugin_panel::wit_ui!();

impl super::exports::craft::plugin::ui_provider_v2::Guest for Plugin {
    /// The same panel as `runtime.ui` in plugin.json, from the one definition in report.rs.
    /// Its labels are always the English ones of plugin.json, never in the language of the Settings:
    /// SolidCraft refuses each call of a plugin whose `describe` differs from the approved manifest
    /// (CamCraftLabs#1504).
    fn describe() -> Declarations {
        declarations(
            crate::options::PANEL,
            report::PANEL_TITLE,
            &report::LAYOUT,
            &crate::manifest::WORKSPACES,
            crate::text::t,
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
