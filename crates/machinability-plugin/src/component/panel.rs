//! The panel's declarations for SolidCraft's `ui-provider.describe`, from the one definition in
//! report.rs (the same as `runtime.ui` in plugin.json). Split from component.rs to keep each
//! file short. Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::Plugin;
use super::craft::plugin::types::PluginError;
use super::craft::plugin::ui::{
    ButtonSpec, Column, Declarations, DockZone, Layout, Node, PanelSpec, SelectionMode, Tab,
    TableSpec, UiEvent, Widget,
};
use crate::report::{self, Widget as W};

/// One layout node as the WIT record, copied from the constants: no JSON, because SolidCraft
/// calls `describe` before every entry, the listener's too, on its fixed fuel (CamCraftLabs#384).
fn widget(w: &W) -> Widget {
    match *w {
        W::Group(children) => Widget::Group(children.to_vec()),
        W::Tabs(tabs) => Widget::Tabs(
            tabs.iter()
                .map(|&(label, child)| Tab {
                    label: label.into(),
                    child,
                })
                .collect(),
        ),
        W::Toolbar(buttons) => Widget::Toolbar(
            buttons
                .iter()
                .map(|&(entry, label)| ButtonSpec {
                    label: label.into(),
                    icon: None,
                    entry: entry.into(),
                })
                .collect(),
        ),
        W::Table {
            bind,
            label,
            on_select,
        } => Widget::Table(TableSpec {
            bind: bind.into(),
            row_id: "id".into(),
            columns: vec![Column {
                key: "text".into(),
                label: label.into(),
                unit: None,
            }],
            select: match on_select {
                Some(_) => SelectionMode::Single,
                None => SelectionMode::None,
            },
            on_select: on_select.map(String::from),
            on_edit: None,
        }),
    }
}

impl super::exports::craft::plugin::ui_provider::Guest for Plugin {
    /// The same panel as `runtime.ui` in plugin.json, from the one definition in report.rs.
    fn describe() -> Declarations {
        Declarations {
            ui_version: 1,
            panels: vec![PanelSpec {
                id: crate::options::PANEL.into(),
                title: report::PANEL_TITLE.into(),
                zones: vec![DockZone::Right, DockZone::Bottom],
                layout: Layout {
                    root: 0,
                    nodes: report::LAYOUT
                        .iter()
                        .map(|w| Node { widget: widget(w) })
                        .collect(),
                },
            }],
            workspaces: Vec::new(),
        }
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
