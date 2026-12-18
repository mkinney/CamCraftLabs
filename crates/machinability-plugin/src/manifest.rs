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
/// the design are the "Apply fix" entries': `solid.fillet` (CamCraftLabs#264), and
/// `solid.cylinder`, `solid.offset_face` and `timeline.edit` for the holes and radii
/// (CamCraftLabs#312), which read the feature of a radius with `inspect.face_kernel_info` and
/// `timeline.inspect`. None of these is in a command group (SolidCraft 0.60.2 `plugin.rs`
/// `command_group`), so `file` stays the only group asked for. `view.fit` frames the faces a
/// click in the panel selects (CamCraftLabs#309): SolidCraft applies a run's last `view.fit`
/// after the run (its `docs/plugins.md`, "View commands"). `storage.get` and `storage.set` read
/// and write the plugin's own data in the open design, the pass/fail requirement
/// (CamCraftLabs#398, `storage@0.1`) and the machining intent (CamCraftLabs#396); they are in no
/// command group either, and reach no other plugin's data.
/// `timeline.add` only tests a corner fix's fillet, and `timeline.delete` only takes back a
/// fillet the same run made: each test, and the fix when the check after it fails
/// (CamCraftLabs#461, partial.rs). `timeline.redefine` turns the Fillet feature of a round outside
/// edge into a Chamfer feature of the same edges (CamCraftLabs#573); it is in no command group
/// either, and the slot fix of CamCraftLabs#573 is a `solid.offset_face`.
pub const COMMANDS: [&str; 16] = [
    "inspect.measure",
    "file.export_step",
    "model.faces",
    "select.set",
    "solid.fillet",
    "view.fit",
    "solid.cylinder",
    "solid.offset_face",
    "inspect.face_kernel_info",
    "timeline.inspect",
    "timeline.edit",
    "timeline.add",
    "timeline.delete",
    "timeline.redefine",
    "storage.get",
    "storage.set",
];
/// The format number of the plugin's data in a design (`runtime.data_format`, `storage@0.1`):
/// the document `{"requirement": "<line>", "intent": {...}, "tapped": [...]}` (CamCraftLabs#398,
/// #395, #616; every key optional, and each version keeps the key it does not know, so the intent
/// and the confirmed threads did not raise it). A
/// later change of its form raises it and converts older data on read (SolidCraft
/// `docs/plugins.md`, "Formats").
pub const DATA_FORMAT: u32 = 1;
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
/// the Plugins menu and the Model tab's Plugins group. The entries that CamCraftLabs#307 lists have
/// its names, except `fix`: it rounds every sharp corner unless its dialog says otherwise
/// (CamCraftLabs#309), so "Fix this corner" would be wrong for it.
pub const ENTRIES: [(&str, &str, &str); 23] = [
    (
        "rate",
        "Rate this design",
        "Rates how easy the open design is to mill on a 3-axis mill and shows the score, the setups and the findings in the Rating results panel.",
    ),
    (
        "show",
        "Show a finding",
        "Panel only: selects and frames the faces of the clicked row; a rule shows only its findings, a group opens its places.",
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
        "Fix the chosen row",
        "Panel only: rounds the sharp corners of the chosen row: one place, a group or the rule.",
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
        "show-all",
        "Show all",
        "Panel only: lists the findings of every rule again after a rule row was clicked.",
    ),
    (
        "log-save",
        "Save the log to a file",
        "Panel only: writes the panel's last runs to machinability-log.txt in the work folder.",
    ),
    // The panel's Export report button (CamCraftLabs#574).
    (
        "report-save",
        "Export a shop report",
        "Panel only: rates the design again and writes a shop report to machinability-report.md in the work folder.",
    ),
    (
        "fix-finding",
        "Fix a hole or a small radius",
        "Fixes one hole, small-radius, round-edge or deep-slot finding as one undoable edit: give the action and the finding's number or a point near it.",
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
    (
        "fix-chamfer-edge",
        "Chamfer instead of the round",
        "Panel only: makes the round outside edge of the chosen row a 45 degree chamfer of the same width, in its Fillet feature.",
    ),
    (
        "fix-widen-slot",
        "Widen to a common cutter",
        "Panel only: moves the walls of the chosen deep narrow slot back until it is as wide as the smallest common end mill that reaches its depth.",
    ),
    (
        "set-intent",
        "Set the machining intent",
        "Keeps the material, machine, finish, smallest tool, stock and whether the part is hardened in the design; every rating of it then uses them. One undo step.",
    ),
    (
        "intent",
        "Show the machining intent",
        "Reads the machining intent kept in the design: material, machine, finish, smallest tool, stock and hardened. It changes nothing.",
    ),
    // The panel's Edit intent button (CamCraftLabs#396).
    (
        crate::intent::EDIT_ENTRY,
        "Edit the machining intent",
        "Opens Set the machining intent filled with the design's intent; a design without one starts from the plugin settings.",
    ),
    // The panel's Confirm threads button (CamCraftLabs#616).
    (
        crate::tapped::ENTRY,
        "Confirm threads",
        "Panel only: keeps the threads the rating proposes for its tap drill holes in the design and rates again, checking those holes as threads.",
    ),
];
/// The buttons at the top of the panel: always there, above the rating (CamCraftLabs#309), with
/// **Edit intent** for the design's machining intent (CamCraftLabs#396), **Export report**
/// for a shop report (CamCraftLabs#574), and **Confirm threads** for the rating's tap drill
/// proposals (CamCraftLabs#616).
pub const TOP_BUTTONS: [(&str, &str); 6] = [
    ("rate", "Rate again"),
    ("fix-all", "Fix all sharp corners"),
    ("report-save", "Export report"),
    ("settings", "Settings"),
    (crate::tapped::ENTRY, "Confirm threads"),
    (crate::intent::EDIT_ENTRY, "Edit intent"),
];
/// The panel's buttons of the hole and radius fixes (CamCraftLabs#312), one per
/// `machinability::holefix::Action`, each acting on the row clicked last and only on rows of
/// its own rule: `fix-<action id>`, named as the action's title.
pub const HOLE_BUTTONS: [(&str, &str); 7] = [
    ("fix-through", "Make it a through hole"),
    ("fix-shorten", "Shorten the hole"),
    ("fix-smaller-drill", "Smaller common drill"),
    ("fix-larger-drill", "Larger common drill"),
    ("fix-grow-radius", "Grow the radius to the tool"),
    ("fix-chamfer-edge", "Chamfer instead of the round"),
    ("fix-widen-slot", "Widen to a common cutter"),
];
/// The buttons above the findings: they act on the row clicked last, its group, or show every
/// rule again. `fix-row` and `fix-like` have their own words here, not their names in [`ENTRIES`]:
/// the button stands above the list whose chosen row it acts on (CamCraftLabs#309).
pub const FIX_BUTTONS: [(&str, &str); 3] = [
    ("fix-row", "Fix chosen"),
    ("fix-like", "Fix all like chosen"),
    ("show-all", "Show all"),
];
/// The button of the Log tab.
pub const LOG_BUTTONS: [(&str, &str); 1] = [("log-save", "Save the log to a file")];
/// The short labels of the ribbon buttons (CamCraftLabs#309: "Rate", "Fix corners"); the
/// Plugins menu and the dialogs keep the entries' full names. Every entry SolidCraft gives a
/// button in the Model tab's Plugins group has one here: without a ribbon slot label the button
/// shows the entry's id (CamCraftLabs#384: "fix-finding"), and SolidCraft 0.60.2 refuses an
/// entry `label` on a command entry (`docs/plugins.md`, "Button and menu labels").
pub const RIBBON_LABELS: [(&str, &str); 4] = [
    ("rate", "Rate"),
    ("fix", "Fix corners"),
    (crate::fixmore::TOOL_ENTRY, "Fix finding"),
    (crate::intent::EDIT_ENTRY, "Intent"),
];
/// The entries only the panel's buttons call, besides `show` (the click on a row).
pub const PANEL_ENTRIES: [&str; 6] = [
    "fix-row",
    "fix-like",
    "fix-all",
    "show-all",
    "log-save",
    "report-save",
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

/// The ribbon slot of entry `name`: a button in [`RIBBON_TAB`] with its short label.
fn ribbon(name: &str) -> Result<Value, String> {
    let label = RIBBON_LABELS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, l)| *l)
        .ok_or_else(|| format!("entry `{name}` has no ribbon label"))?;
    Ok(json!([{"kind": "ribbon", "name": RIBBON_TAB, "label": label}]))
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
    for name in PANEL_ENTRIES {
        // The fixes and the report are jobs (a fillet and a new rating may take long); the list
        // and the log are quick.
        let job = name.starts_with("fix-") || name == "report-save";
        entries.push(json!({"name": name, "effect": "edit", "job": job,
         "input_schema": named(name, event_schema())?}));
    }
    // The hole and radius fixes (CamCraftLabs#312): one tool entry, with its button next to
    // Rate and Fix corners (CamCraftLabs#384), and a panel button each.
    entries.push(
        json!({"name": crate::fixmore::TOOL_ENTRY, "effect": "edit", "job": true,
     "input_schema": named(crate::fixmore::TOOL_ENTRY, crate::fixmore::schema())?,
     "slots": ribbon(crate::fixmore::TOOL_ENTRY)?}),
    );
    for (name, _) in HOLE_BUTTONS {
        entries.push(json!({"name": name, "effect": "edit", "job": true,
         "input_schema": named(name, event_schema())?}));
    }
    // The design's machining intent, for agents and scripts (CamCraftLabs#395): in the Plugins
    // menu, with no button in the Model tab's Plugins group.
    entries.push(
        json!({"name": "set-intent", "effect": "edit", "model_group": false,
     "input_schema": named("set-intent", crate::intent::schema())?}),
    );
    entries.push(
        json!({"name": "intent", "effect": "read", "model_group": false,
     "input_schema": named("intent", event_schema())?}),
    );
    // **Intent** in the ribbon and **Edit intent** in the panel (CamCraftLabs#396): open the
    // `set-intent` dialog filled with the design's intent, which that dialog alone cannot do.
    entries.push(json!({"name": crate::intent::EDIT_ENTRY, "effect": "read",
     "input_schema": named(crate::intent::EDIT_ENTRY, event_schema())?,
     "slots": ribbon(crate::intent::EDIT_ENTRY)?}));
    // **Confirm threads** (CamCraftLabs#616): writes the design's storage and rates again.
    entries.push(
        json!({"name": crate::tapped::ENTRY, "effect": "edit", "job": true,
     "input_schema": named(crate::tapped::ENTRY, crate::tapped::schema())?}),
    );
    Ok(json!({
        "id": ID,
        "name": "Machinability",
        "version": version,
        "description": DESCRIPTION,
        "min_host_version": MIN_HOST_VERSION,
        "updates": {"github": UPDATES_REPO},
        "capabilities": ["commands@0.2", "ui@0.1", "user-storage@0.1", "design@0.1", "forms@0.1", "storage@0.1"],
        "runtime": {
            "module": format!("{ID}.wasm"),
            "data_format": DATA_FORMAT,
            "commands": COMMANDS,
            "entries": entries,
            "listeners": [{"entry": "changed", "on": ["design.changed"]}],
            "permissions": {
                "command_groups": ["file"],
                "files": [{"name": WORK_GRANT, "read": true, "write": true}],
                // The run log's start times (CamCraftLabs#309).
                "clock": true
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
