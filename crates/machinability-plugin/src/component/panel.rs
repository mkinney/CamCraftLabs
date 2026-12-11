//! The panel's declarations for SolidCraft's `ui-provider.describe`, from the one definition in
//! report.rs (the same as `runtime.ui` in plugin.json). Split from component.rs to keep each
//! file short. Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::Plugin;
use super::craft::plugin::types::PluginError;
use super::craft::plugin::ui::{
    ButtonSpec, Column, Declarations, DockZone, Layout, Node, PanelSpec, SelectionMode, Tab,
    TableSpec, UiEvent, Widget,
};
use crate::report;
use serde_json::Value;

fn s(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .into()
}

fn opt(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(String::from)
}

fn widget(w: &Value) -> Widget {
    if let Some(children) = w.get("group").and_then(Value::as_array) {
        return Widget::Group(
            children
                .iter()
                .filter_map(|c| c.as_u64())
                .map(|c| c as u32)
                .collect(),
        );
    }
    if let Some(tabs) = w.get("tabs").and_then(Value::as_array) {
        return Widget::Tabs(
            tabs.iter()
                .map(|t| Tab {
                    label: s(t, "label"),
                    child: t.get("child").and_then(Value::as_u64).unwrap_or(0) as u32,
                })
                .collect(),
        );
    }
    if let Some(buttons) = w.get("toolbar").and_then(Value::as_array) {
        return Widget::Toolbar(
            buttons
                .iter()
                .map(|b| ButtonSpec {
                    label: s(b, "label"),
                    icon: opt(b, "icon"),
                    entry: s(b, "entry"),
                })
                .collect(),
        );
    }
    if let Some(t) = w.get("table") {
        let columns = t
            .get("columns")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        return Widget::Table(TableSpec {
            bind: s(t, "bind"),
            row_id: s(t, "row_id"),
            columns: columns
                .iter()
                .map(|c| Column {
                    key: s(c, "key"),
                    label: s(c, "label"),
                    unit: opt(c, "unit"),
                })
                .collect(),
            select: match t.get("select").and_then(Value::as_str) {
                Some("single") => SelectionMode::Single,
                Some("multi") => SelectionMode::Multi,
                _ => SelectionMode::None,
            },
            on_select: opt(t, "on_select"),
            on_edit: opt(t, "on_edit"),
        });
    }
    Widget::Text(s(w, "text"))
}

impl super::exports::craft::plugin::ui_provider::Guest for Plugin {
    /// The same panel as `runtime.ui` in plugin.json, from the one definition in report.rs.
    fn describe() -> Declarations {
        let d = report::panel_declarations();
        let panels = d["panels"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|p| PanelSpec {
                id: s(p, "id"),
                title: s(p, "title"),
                zones: vec![DockZone::Right, DockZone::Bottom],
                layout: Layout {
                    root: 0,
                    nodes: p["layout"]["nodes"]
                        .as_array()
                        .cloned()
                        .unwrap_or_default()
                        .iter()
                        .map(|n| Node {
                            widget: widget(&n["widget"]),
                        })
                        .collect(),
                },
            })
            .collect();
        Declarations {
            ui_version: 1,
            panels,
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
