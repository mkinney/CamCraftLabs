//! The plugin's manifest, `plugin.json`, made from the same definitions as the code (the dialog
//! in options.rs, the panel in report.rs), so the two cannot drift. Provenance: the fields are
//! SolidCraft's manifest as its `docs/plugins.md` and plugin guide describe it (v0.60.2).

use crate::{STEP_FILE, WORK_GRANT, options, report};
use serde_json::{Value, json};

/// The plugin's id: its folder name and the prefix of its commands (`machinability.rate`).
pub const ID: &str = "machinability";
/// The repository its releases come from (CamCraftLabs#222).
pub const UPDATES_REPO: &str = "mkinney/solidcraft-machinability";
/// The SolidCraft release the plugin is built and tested against (wit/plugin.wit, CI).
pub const MIN_HOST_VERSION: &str = "0.60.2";
/// The SolidCraft commands the plugin calls; nothing else is allowed to it. The ones that change
/// the design are the "Apply fix" entries': `solid.fillet` (CamCraftLabs#264), and `solid.cone`,
/// `solid.cylinder`, `solid.offset_face` and `timeline.edit` for the holes and radii
/// (CamCraftLabs#312), which read the feature of a radius with `inspect.face_kernel_info` and
/// `timeline.inspect`. None of these is in a command group (SolidCraft 0.60.2 `plugin.rs`
/// `command_group`), so `file` stays the only group asked for.
pub const COMMANDS: [&str; 11] = [
    "inspect.measure",
    "file.export_step",
    "model.faces",
    "select.set",
    "solid.fillet",
    "solid.cone",
    "solid.cylinder",
    "solid.offset_face",
    "inspect.face_kernel_info",
    "timeline.inspect",
    "timeline.edit",
];
/// The summary of the install dialog and the plugin's card: what it does, what Fix does, and the
/// privacy line on its own (CamCraftLabs#307). SolidCraft 0.60.2 takes at most 240 printable
/// characters on one line (`craft-plugin` `validate`), so the sentences follow each other.
pub const DESCRIPTION: &str = "Rates how easy the open design is to mill on a 3-axis mill: a score, the setups and each finding on its faces. Fix rounds sharp corners and fixes holes and small radii, as normal undoable edits. Runs on your computer; no network access.";
/// The ribbon tab of the Rate and Fix buttons: one of the Design tab names that SolidCraft 0.60.2's
/// `docs/plugins.md` lists ("Menu and ribbon entries"), so the buttons are in a Machinability
/// group of that tab and not in the Plugins tab.
pub const RIBBON_TAB: &str = "Inspect";
/// Each entry's human name and what it does, in manifest order. The name is the schema `title`:
/// the Plugins-menu row and the dialog title (SolidCraft 0.60.2 refuses an entry `label` on a
/// command entry); the text is the schema `description`, which agents read in `plugin.tools`.
/// "Panel only" entries are the ones only the docked panel calls: SolidCraft leaves them out of
/// the Plugins menu and the Model tab's Plugins group.
pub const ENTRIES: [(&str, &str, &str); 15] = [
    (
        "rate",
        "Rate this design",
        "Rates how easy the open design is to mill on a 3-axis mill and shows the score, the setups and the findings in the Machinability panel.",
    ),
    (
        "show",
        "Show a finding",
        "Panel only: selects the faces of the finding clicked in the Machinability panel.",
    ),
    (
        "settings",
        "Settings",
        "Panel only: opens the rating settings (material, tool directions, tool, stock and machine travel).",
    ),
    (
        "changed",
        "Is the machinability rating current?",
        "Runs by itself after each design change and marks the panel's rating as out of date; it changes nothing.",
    ),
    (
        "fix",
        "Fix sharp corners",
        "Rounds sharp inside corners to your tool radius, as normal undoable fillets: every one, one finding, or all like one.",
    ),
    (
        "fix-row",
        "Fix this corner",
        "Panel only: rounds the sharp corner of the chosen row.",
    ),
    (
        "fix-like",
        "Fix all like this",
        "Panel only: rounds every sharp corner like the chosen row.",
    ),
    (
        "fix-all",
        "Fix all sharp corners",
        "Panel only: rounds every sharp inside corner of the design.",
    ),
    (
        "fix-finding",
        "Fix a hole or a small radius",
        "Fixes one hole or small-radius finding as one undoable edit: give the action and the finding's number or a point near it.",
    ),
    (
        "fix-drill-point",
        "Drill-point bottom (118 deg)",
        "Panel only: gives the flat-bottom hole of the chosen row a 118 degree drill-point bottom.",
    ),
    (
        "fix-through",
        "Make it a through hole",
        "Panel only: cuts the floor of the chosen row's hole away when it is within 3 mm of the other side.",
    ),
    (
        "fix-shorten",
        "Shorten the hole",
        "Panel only: makes the deep hole of the chosen row as deep as the rule's limit.",
    ),
    (
        "fix-smaller-drill",
        "Smaller common drill",
        "Panel only: makes the hole of the chosen row the next smaller common drill size.",
    ),
    (
        "fix-larger-drill",
        "Larger common drill",
        "Panel only: makes the hole of the chosen row the next larger common drill size.",
    ),
    (
        "fix-grow-radius",
        "Grow the radius to the tool",
        "Panel only: grows the small inside radius of the chosen row to the tool radius in its Fillet feature.",
    ),
];
/// The panel's fix buttons, each an entry: the finding clicked last, its group, or all. The
/// button text is the entry's name in [`ENTRIES`].
pub const FIX_BUTTONS: [(&str, &str); 3] = [
    ("fix-row", "Fix this corner"),
    ("fix-like", "Fix all like this"),
    ("fix-all", "Fix all sharp corners"),
];
/// The panel's buttons of the hole and radius fixes (CamCraftLabs#312), one per
/// `machinability::holefix::Action`, each acting on the row clicked last and only on rows of
/// its own rule: `fix-<action id>`, named as the action's title.
pub const HOLE_BUTTONS: [(&str, &str); 6] = [
    ("fix-drill-point", "Drill-point bottom (118 deg)"),
    ("fix-through", "Make it a through hole"),
    ("fix-shorten", "Shorten the hole"),
    ("fix-smaller-drill", "Smaller common drill"),
    ("fix-larger-drill", "Larger common drill"),
    ("fix-grow-radius", "Grow the radius to the tool"),
];

/// The name and text of entry `name` in [`ENTRIES`].
pub fn entry_text(name: &str) -> Option<(&'static str, &'static str)> {
    ENTRIES
        .iter()
        .find(|(n, _, _)| *n == name)
        .map(|(_, title, text)| (*title, *text))
}

/// `schema` with the title and description of entry `name`.
fn named(name: &str, mut schema: Value) -> Result<Value, String> {
    let (title, text) = entry_text(name).ok_or_else(|| format!("entry `{name}` has no name"))?;
    schema["title"] = json!(title);
    schema["description"] = json!(text);
    Ok(schema)
}

/// Budgets of one run. Fuel is at SolidCraft's default ceiling (100,000,000,000), so installing
/// asks for no more fuel than a plugin gets anyway; `rate` is a job, so it may run up to
/// SolidCraft's fixed ten minutes.
pub const FUEL: u64 = 100_000_000_000;
/// Memory, above SolidCraft's default ceiling of 128 MiB, which the demo part of
/// CamCraftLabs#267 crossed (CamCraftLabs#315). CI measures the demo part and a part of
/// about 500 faces (`plugin_ci.py usage` fails when a peak passes half of this); the reason
/// for this value is in docs/decisions/315-plugin-memory.md. Install shows the request and
/// the user approves it.
pub const MEMORY_MIB: u64 = 512;

fn event_schema() -> Value {
    json!({"type": "object", "additionalProperties": true, "properties": {}})
}

/// The ribbon slot of entry `name`: a button in [`RIBBON_TAB`] that reads the entry's name.
fn ribbon(name: &str) -> Result<Value, String> {
    let (title, _) = entry_text(name).ok_or_else(|| format!("entry `{name}` has no name"))?;
    Ok(json!([{"kind": "ribbon", "name": RIBBON_TAB, "label": title}]))
}

/// The whole manifest of version `version`.
pub fn manifest(version: &str) -> Result<Value, String> {
    let mut entries = vec![
        // No entry `label`: SolidCraft 0.60.2's `plugin check` allows one only on an
        // import or export entry. The ribbon slot's label names the button; the
        // schema's `title` names the Plugins menu row and the dialog.
        json!({"name": "rate", "effect": "edit", "job": true,
         "input_schema": named("rate", options::rate_schema()?)?,
         "slots": ribbon("rate")?}),
        json!({"name": "show", "effect": "edit", "input_schema": named("show", event_schema())?}),
        json!({"name": "settings", "effect": "read",
         "input_schema": named("settings", event_schema())?}),
        json!({"name": "changed", "effect": "read", "model_group": false,
         "input_schema": named("changed", event_schema())?}),
        // Apply fix (CamCraftLabs#264): edits the design, as one undo step.
        json!({"name": "fix", "effect": "edit", "job": true,
         "input_schema": named("fix", options::fix_schema())?,
         "slots": ribbon("fix")?}),
    ];
    for (name, _) in FIX_BUTTONS {
        entries.push(json!({"name": name, "effect": "edit", "job": true,
         "input_schema": named(name, event_schema())?}));
    }
    // The hole and radius fixes (CamCraftLabs#312): one tool entry, and a panel button each.
    entries.push(
        json!({"name": crate::fixmore::TOOL_ENTRY, "effect": "edit", "job": true,
     "input_schema": named(crate::fixmore::TOOL_ENTRY, crate::fixmore::schema())?}),
    );
    for (name, _) in HOLE_BUTTONS {
        entries.push(json!({"name": name, "effect": "edit", "job": true,
         "input_schema": named(name, event_schema())?}));
    }
    Ok(json!({
        "id": ID,
        "name": "Machinability",
        "version": version,
        "description": DESCRIPTION,
        "min_host_version": MIN_HOST_VERSION,
        "updates": {"github": UPDATES_REPO},
        "capabilities": ["commands@0.2", "ui@0.1", "user-storage@0.1", "design@0.1", "forms@0.1"],
        "runtime": {
            "module": format!("{ID}.wasm"),
            "commands": COMMANDS,
            "entries": entries,
            "listeners": [{"entry": "changed", "on": ["design.changed"]}],
            "permissions": {
                "command_groups": ["file"],
                "files": [{"name": WORK_GRANT, "read": true, "write": true}]
            },
            "ui": report::panel_declarations(),
            "limits": {"fuel": FUEL, "memory_mib": MEMORY_MIB, "deadline_ms": 30000, "stack_kib": 1024}
        }
    }))
}

/// The file the design is exported to, for the guide and the tests.
pub fn step_file() -> String {
    format!("{WORK_GRANT}/{STEP_FILE}")
}
