//! The panel's widgets (CamCraftLabs#571, #1386): at the top the check and the answer; under them the
//! tabs Fix (one step at a time), All (one line for each kind of problem or tip, which a click opens,
//! CamCraftLabs#1415), Mold and Pour (the advice for the pour, CamCraftLabs#1406), each with the status
//! under its buttons, as `runtime.ui` in plugin.json and `ui-provider.describe` give them. The widgets and the declarations are the
//! `plugin-panel` crate's (CamCraftLabs#575).
//! Provenance: our own layout against SolidCraft's panel widgets (Apache-2.0), v0.60.2.

use crate::steps;
use plugin_panel::{self as panel, Widget, Workspace};
use serde_json::Value;

/// The buttons at the top of the panel: the entry and the text id of the label.
pub const TOP_BUTTONS: [(&str, &str); 2] =
    [("check", "button.check"), ("settings", "button.settings")];
/// **Fix this**, and the button that picks another way.
pub const STEP_FIX: [(&str, &str); 2] = [
    (steps::FIX, "button.step-fix"),
    (steps::OTHER, "entry.step-other.title"),
];
/// The buttons under them.
pub const STEP_BUTTONS: [(&str, &str); 3] = [
    (steps::BACK, "entry.step-back.title"),
    (steps::NEXT, "entry.step-next.title"),
    (steps::WHY, "entry.step-why.title"),
];
/// The buttons for the whole part, in the tab All.
pub const PART_BUTTONS: [(&str, &str); 2] = [
    ("fix-draft", "button.fix-draft"),
    ("fix-corners", "button.fix-corners"),
];
/// The button under them: every line open.
pub const LIST_BUTTONS: [(&str, &str); 1] = [("show-all", "entry.show-all.title")];
/// The plugin's workspace: the ribbon has the actions that are seldom used, and the panel stands
/// beside it. Its buttons are always on, so each one does something in every design. **Settings**
/// is in the panel too, because its texts send a beginner there.
pub const WORKSPACES: [Workspace; 1] = [Workspace {
    id: crate::manifest::ID,
    name: crate::manifest::NAME,
    // Not the Design workspace's icon (CamCraftLabs#1505): the plugin's own workspace, looking a
    // part over, from SolidCraft's icon set.
    icon: "eye",
    groups: &[
        ("ribbon.group.setup", &["settings"]),
        ("ribbon.group.save", &["export-report"]),
    ],
    // It says "Press Check part first" in a panel that no check has drawn yet (CamCraftLabs#1498).
    on_enter: "changed",
    on_exit: "leave",
}];
/// The button of the tab Make mold.
pub const MOLD_BUTTONS: [(&str, &str); 1] = [("make-mold", "button.make-mold")];

/// The panel's widgets, the root first. Plain constants, as the machinability panel's:
/// SolidCraft calls `describe` before the `design.changed` listener too, and building it
/// through JSON costs too much of the listener's fixed fuel (CamCraftLabs#384). Each label is a
/// text id; the declarations look it up (text.rs). The panel of the workspace is about 250 points
/// wide, so no row has more buttons than fit in it, and the list above the tabs always has two rows,
/// so the tabs never move under the mouse. The status stands right under the buttons of each tab, and
/// then what they do now or why they are grey: that is in sight there, however far the table below is
/// scrolled (CamCraftLabs#1498).
pub const LAYOUT: [Widget; 24] = [
    Widget::Group(&[1, 2, 3]),
    Widget::Toolbar(&TOP_BUTTONS),
    Widget::List { bind: "/summary" },
    Widget::Tabs(&[
        ("panel.tab.fix", 4),
        ("panel.tab.all", 10),
        ("panel.tab.mold", 16),
        ("panel.tab.pour", 21),
    ]),
    Widget::Group(&[5, 6, 7, 8, 9]),
    Widget::Switched(&STEP_FIX),
    Widget::Switched(&STEP_BUTTONS),
    STATUS,
    Widget::List { bind: "/say-fix" },
    panel::table("/step", "panel.step"),
    Widget::Group(&[11, 12, 13, 14, 15]),
    Widget::Switched(&PART_BUTTONS),
    Widget::Switched(&LIST_BUTTONS),
    STATUS,
    Widget::List { bind: "/say-all" },
    Widget::Table {
        bind: "/findings",
        label: "panel.list",
        on_select: Some("show"),
    },
    Widget::Group(&[17, 18, 19, 20]),
    Widget::Switched(&MOLD_BUTTONS),
    STATUS,
    Widget::List { bind: "/say-mold" },
    Widget::Table {
        bind: "/mold",
        label: "panel.mold",
        on_select: Some("show"),
    },
    Widget::Group(&[22, 23]),
    STATUS,
    Widget::Table {
        bind: "/pour",
        label: "panel.pour",
        on_select: Some("show"),
    },
];

/// The status, in each tab.
const STATUS: Widget = Widget::List { bind: "/status" };

/// The panel, as `runtime.ui` in plugin.json and `ui-provider.describe` give them.
pub fn panel_declarations() -> Value {
    panel::declarations(
        crate::options::PANEL,
        crate::report::PANEL_TITLE,
        crate::report::PANEL_HEIGHT,
        &LAYOUT,
        &WORKSPACES,
        crate::text::t,
    )
}
