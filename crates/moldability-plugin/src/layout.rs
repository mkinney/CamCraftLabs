//! The panel's widgets: the buttons, the summary, the findings and the hints (CamCraftLabs#571),
//! as `runtime.ui` in plugin.json and `ui-provider.describe` give them.
//! Provenance: our own layout against SolidCraft's panel widgets (Apache-2.0), v0.60.2.

use machinability_plugin::report::Widget;
use serde_json::{Map, Value, json};

/// The buttons at the top of the panel.
pub const TOP_BUTTONS: [(&str, &str); 4] = [
    ("check", "Check again"),
    ("fix-draft", "Fix draft"),
    ("fix-corners", "Round corners"),
    ("settings", "Settings"),
];

/// The panel's widgets, the root first. Plain constants, as the machinability panel's:
/// SolidCraft calls `describe` before the `design.changed` listener too, and building it
/// through JSON costs too much of the listener's fixed fuel (CamCraftLabs#384).
pub const LAYOUT: [Widget; 5] = [
    Widget::Group(&[1, 2, 3, 4]),
    Widget::Toolbar(&TOP_BUTTONS),
    Widget::Table {
        bind: "/summary",
        label: "Summary",
        on_select: None,
    },
    Widget::Table {
        bind: "/findings",
        label: "Findings, most serious first: click one",
        on_select: Some("show"),
    },
    Widget::Table {
        bind: "/hints",
        label: "Hints, advice only (gate, weld lines, vent): click one",
        on_select: Some("show"),
    },
];

/// The panel, as `runtime.ui` in plugin.json and `ui-provider.describe` give it.
pub fn panel_declarations() -> Value {
    let nodes: Vec<Value> = LAYOUT
        .iter()
        .map(|w| match w {
            Widget::Group(children) => json!({"widget": {"group": children}}),
            Widget::Tabs(tabs) => json!({"widget": {"tabs": tabs
                .iter()
                .map(|(label, child)| json!({"label": label, "child": child}))
                .collect::<Vec<_>>()}}),
            Widget::Toolbar(buttons) => json!({"widget": {"toolbar": buttons
                .iter()
                .map(|(entry, label)| json!({"label": label, "icon": null, "entry": entry}))
                .collect::<Vec<_>>()}}),
            Widget::Table {
                bind,
                label,
                on_select,
            } => json!({"widget": {"table": {"bind": bind, "row_id": "id",
                "columns": [{"key": "text", "label": label, "unit": null}],
                "select": if on_select.is_none() { "none" } else { "single" },
                "on_select": on_select, "on_edit": null}}}),
        })
        .collect();
    let mut p = Map::new();
    p.insert("id".into(), json!(crate::options::PANEL));
    p.insert("title".into(), json!(crate::report::PANEL_TITLE));
    p.insert("zones".into(), json!(["right", "bottom"]));
    p.insert("default_height".into(), json!(crate::report::PANEL_HEIGHT));
    p.insert("layout".into(), json!({"root": 0, "nodes": nodes}));
    json!({"ui_version": 1, "panels": [Value::Object(p)], "workspaces": []})
}
