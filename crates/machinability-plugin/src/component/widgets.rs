//! The panel's widgets as SolidCraft's WIT types, from the JSON of `report::panel_declarations`
//! (the same declarations as `runtime.ui` in plugin.json). WebAssembly build only.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

use super::craft::plugin::ui::{ButtonSpec, Column, SelectionMode, TableSpec, Widget};
use serde_json::Value;

pub(super) fn s(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .into()
}

fn opt(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(String::from)
}

pub(super) fn widget(w: &Value) -> Widget {
    if let Some(children) = w.get("group").and_then(Value::as_array) {
        return Widget::Group(
            children
                .iter()
                .filter_map(|c| c.as_u64())
                .map(|c| c as u32)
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
