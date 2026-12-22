//! The panel's layout as plain constants, and its declarations as `runtime.ui` in plugin.json
//! holds them (CamCraftLabs#384, #575). The component's `ui-provider.describe` copies the same
//! constants into the WIT records without any JSON ([`crate::wit_ui`]): SolidCraft calls
//! `describe` before every entry of a panel plugin, the `design.changed` listener's too, and the
//! JSON way cost about 700,000 of the listener's fixed 1,000,000 fuel in #389's mock harness.
//! Provenance: our own code against SolidCraft's panel declarations (Apache-2.0), v0.60.2.

use crate::text::Lookup;
use serde_json::{Map, Value, json};

/// One node of the panel's layout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Widget {
    /// The children's node numbers.
    Group(&'static [u32]),
    /// (label, child node) per tab.
    Tabs(&'static [(&'static str, u32)]),
    /// (entry, label) per button.
    Toolbar(&'static [(&'static str, &'static str)]),
    /// A one-column table of text rows with the id `id`; a click calls `on_select`.
    Table {
        bind: &'static str,
        label: &'static str,
        on_select: Option<&'static str>,
    },
}

/// A table that a click does not select.
pub const fn table(bind: &'static str, label: &'static str) -> Widget {
    Widget::Table {
        bind,
        label,
        on_select: None,
    }
}

/// One layout node as plugin.json's JSON.
fn node(w: &Widget, text: Lookup) -> Value {
    match w {
        Widget::Group(children) => json!({"widget": {"group": children}}),
        Widget::Tabs(tabs) => json!({"widget": {"tabs": tabs
            .iter()
            .map(|(label, child)| json!({"label": text(label), "child": child}))
            .collect::<Vec<_>>()}}),
        Widget::Toolbar(buttons) => json!({"widget": {"toolbar": buttons
            .iter()
            .map(|(entry, label)| json!({"label": text(label), "icon": null, "entry": entry}))
            .collect::<Vec<_>>()}}),
        Widget::Table {
            bind,
            label,
            on_select,
        } => json!({"widget": {"table": {"bind": bind, "row_id": "id",
            "columns": [{"key": "text", "label": text(label), "unit": null}],
            "select": if on_select.is_none() { "none" } else { "single" },
            "on_select": on_select, "on_edit": null}}}),
    }
}

/// The declarations of one panel `id` titled `title`, docked right or bottom, first `height`
/// points tall (a manifest hint the WIT records do not carry), with `layout`'s nodes (node 0 is
/// the root), as `runtime.ui` in plugin.json holds them. Every table has one text column:
/// SolidCraft 0.60.2 gives each column the same width and cuts a cell's text at its edge
/// (CamCraftLabs#309). `text` gives the text of the title and of each label ([`crate::text`]).
pub fn declarations(
    id: &str,
    title: &'static str,
    height: f64,
    layout: &[Widget],
    text: Lookup,
) -> Value {
    let nodes: Vec<Value> = layout.iter().map(|w| node(w, text)).collect();
    let mut panel = Map::new();
    panel.insert("id".into(), json!(id));
    panel.insert("title".into(), json!(text(title)));
    panel.insert("zones".into(), json!(["right", "bottom"]));
    panel.insert("default_height".into(), json!(height));
    panel.insert("layout".into(), json!({"root": 0, "nodes": nodes}));
    json!({"ui_version": 1, "panels": [Value::Object(panel)], "workspaces": []})
}
