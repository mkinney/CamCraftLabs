//! The panel's widgets (CamCraftLabs#571, #1386): at the top the check, the answer and the status;
//! under them the tabs Fix (one step at a time), All (one line for each kind of problem or tip, the
//! details of the chosen one, and their buttons, CamCraftLabs#1415) and Make mold, as `runtime.ui`
//! in plugin.json and `ui-provider.describe` give them. The widgets and the declarations are the
//! `plugin-panel` crate's (CamCraftLabs#575).
//! Provenance: our own layout against SolidCraft's panel widgets (Apache-2.0), v0.60.2.

use crate::steps;
use plugin_panel::{self as panel, Widget};
use serde_json::Value;

/// The buttons at the top of the panel: the entry and the text id of the label.
pub const TOP_BUTTONS: [(&str, &str); 2] =
    [("check", "button.check"), ("settings", "button.settings")];
/// **Fix this**, alone in its row of the tab Fix.
pub const STEP_FIX: [(&str, &str); 1] = [(steps::FIX, "button.step-fix")];
/// The buttons under it.
pub const STEP_BUTTONS: [(&str, &str); 4] = [
    (steps::BACK, "entry.step-back.title"),
    (steps::NEXT, "entry.step-next.title"),
    (steps::WHY, "entry.step-why.title"),
    (steps::OTHER, "entry.step-other.title"),
];
/// The buttons for the whole part, in the tab All.
pub const PART_BUTTONS: [(&str, &str); 4] = [
    ("fix-draft", "button.fix-draft"),
    ("fix-corners", "button.fix-corners"),
    ("export-report", "button.export-report"),
    ("show-all", "entry.show-all.title"),
];
/// The columns of the tab All: the key (`plugin_panel::overview::KEYS`) and the text id.
const COLUMNS: [(&str, &str); 4] = [
    ("problem", "panel.column.problem"),
    ("where", "panel.column.where"),
    ("bad", "panel.column.bad"),
    ("fix", "panel.column.fix"),
];
/// The button of the tab Make mold.
pub const MOLD_BUTTONS: [(&str, &str); 1] = [("make-mold", "button.make-mold")];

/// The panel's widgets, the root first. Plain constants, as the machinability panel's:
/// SolidCraft calls `describe` before the `design.changed` listener too, and building it
/// through JSON costs too much of the listener's fixed fuel (CamCraftLabs#384). Each label is a
/// text id; the declarations look it up (text.rs).
pub const LAYOUT: [Widget; 15] = [
    Widget::Group(&[1, 2, 3]),
    Widget::Toolbar(&TOP_BUTTONS),
    panel::table("/summary", "panel.summary"),
    Widget::Tabs(&[
        ("panel.tab.fix", 4),
        ("panel.tab.all", 8),
        ("button.make-mold", 12),
    ]),
    Widget::Group(&[5, 6, 7]),
    panel::table("/step", "panel.step"),
    Widget::Toolbar(&STEP_FIX),
    Widget::Toolbar(&STEP_BUTTONS),
    Widget::Group(&[9, 10, 11]),
    Widget::Toolbar(&PART_BUTTONS),
    Widget::Columns {
        bind: "/overview",
        columns: &COLUMNS,
        on_select: Some("show"),
    },
    Widget::Table {
        bind: "/findings",
        label: "panel.details",
        on_select: Some("show"),
    },
    Widget::Group(&[13, 14]),
    Widget::Toolbar(&MOLD_BUTTONS),
    panel::table("/mold", "panel.mold"),
];

/// The panel, as `runtime.ui` in plugin.json and `ui-provider.describe` give them.
pub fn panel_declarations() -> Value {
    panel::declarations(
        crate::options::PANEL,
        crate::report::PANEL_TITLE,
        crate::report::PANEL_HEIGHT,
        &LAYOUT,
        crate::text::t,
    )
}
