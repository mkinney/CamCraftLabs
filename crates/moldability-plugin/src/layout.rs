//! The panel's widgets: the buttons, the summary, the findings and the hints (CamCraftLabs#571),
//! as `runtime.ui` in plugin.json and `ui-provider.describe` give them. The widgets and the
//! declarations are the `plugin-panel` crate's (CamCraftLabs#575).
//! Provenance: our own layout against SolidCraft's panel widgets (Apache-2.0), v0.60.2.

use plugin_panel::{self as panel, Widget};
use serde_json::Value;

/// The buttons at the top of the panel.
pub const TOP_BUTTONS: [(&str, &str); 6] = [
    ("check", "Check again"),
    ("fix-draft", "Fix draft"),
    ("fix-corners", "Round corners"),
    ("make-mold", "Make mold"),
    ("export-report", "Export report"),
    ("settings", "Settings"),
];

/// The panel's widgets, the root first. Plain constants, as the machinability panel's:
/// SolidCraft calls `describe` before the `design.changed` listener too, and building it
/// through JSON costs too much of the listener's fixed fuel (CamCraftLabs#384).
pub const LAYOUT: [Widget; 5] = [
    Widget::Group(&[1, 2, 3, 4]),
    Widget::Toolbar(&TOP_BUTTONS),
    panel::table("/summary", "Summary"),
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

/// The panel, as `runtime.ui` in plugin.json and `ui-provider.describe` give them.
pub fn panel_declarations() -> Value {
    panel::declarations(
        crate::options::PANEL,
        crate::report::PANEL_TITLE,
        crate::report::PANEL_HEIGHT,
        &LAYOUT,
    )
}
