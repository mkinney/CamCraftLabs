//! The panel's declarations for SolidCraft's `ui-provider.describe`, built from the constants of
//! panel.rs that plugin.json's `runtime.ui` is built from, so the two are the same panel.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.67.0.

use super::Plugin;
use super::craft::plugin::types::PluginError;
use super::craft::plugin::ui::{
    ButtonSpec, Column, Declarations, DockZone, Layout, Node, PanelSpec, SelectionMode, TableSpec,
    UiEvent, Widget,
};
use crate::panel::{
    BUTTONS, COLUMNS, GROUPS, ON_EDIT, ON_SELECT, PANEL, STATUS, STATUS_COLUMN, TIDY, TIDY_COLUMNS,
};
use crate::text::t;

fn column((key, label): (&str, &str)) -> Column {
    Column {
        key: key.into(),
        label: t(label),
        unit: None,
    }
}

/// A table; `on` is (click entry, double-click entry) for a table whose rows can be picked.
fn table(bind: &str, columns: Vec<Column>, on: Option<(&str, &str)>) -> Widget {
    Widget::Table(TableSpec {
        bind: bind.into(),
        row_id: "id".into(),
        columns,
        select: match on {
            Some(_) => SelectionMode::Single,
            None => SelectionMode::None,
        },
        on_select: on.map(|(select, _)| select.to_string()),
        on_edit: on.map(|(_, edit)| edit.to_string()),
    })
}

impl super::exports::craft::plugin::ui_provider::Guest for Plugin {
    /// The same panel as `runtime.ui` in plugin.json (panel::declarations).
    fn describe() -> Declarations {
        let toolbar = BUTTONS
            .iter()
            .map(|(entry, label)| ButtonSpec {
                label: t(label),
                icon: None,
                entry: (*entry).into(),
            })
            .collect();
        let nodes = vec![
            Widget::Group(vec![1, 2, 3, 4]),
            Widget::Toolbar(toolbar),
            table(STATUS, vec![column(STATUS_COLUMN)], None),
            table(
                GROUPS,
                COLUMNS.iter().map(|c| column(*c)).collect(),
                Some((ON_SELECT, ON_EDIT)),
            ),
            table(
                TIDY,
                TIDY_COLUMNS.iter().map(|c| column(*c)).collect(),
                None,
            ),
        ];
        Declarations {
            ui_version: 1,
            panels: vec![PanelSpec {
                id: PANEL.into(),
                title: t("panel.title"),
                zones: vec![DockZone::Right, DockZone::Bottom],
                layout: Layout {
                    root: 0,
                    nodes: nodes.into_iter().map(|widget| Node { widget }).collect(),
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
