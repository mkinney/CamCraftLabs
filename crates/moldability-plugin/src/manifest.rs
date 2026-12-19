//! The plugin's manifest, `plugin.json`, made from the same definitions as the code (the dialog
//! in options.rs, the panel in report.rs), so the two cannot drift. Provenance: the fields are
//! SolidCraft's manifest as its `docs/plugins.md` and plugin guide describe it (v0.60.2), laid
//! out as the machinability plugin's (CamCraftLabs#220).

use crate::{STEP_FILE, WORK_GRANT, options, report};
use serde_json::{Value, json};

/// The plugin's id: its folder name and the prefix of its commands (`moldability.check`).
pub const ID: &str = "moldability";
/// The plugin's name (CamCraftLabs#371: "Moldability", so it does not collide with another
/// author's mold-maker plugin).
pub const NAME: &str = "Moldability";
/// The repository its releases come from (CamCraftLabs#371).
pub const UPDATES_REPO: &str = "mkinney/solidcraft-moldability";
/// The SolidCraft release the plugin is built and tested against (wit/plugin.wit, CI).
pub const MIN_HOST_VERSION: &str = "0.60.2";
/// The SolidCraft commands the plugin calls; nothing else is allowed to it. `solid.draft` and
/// `solid.fillet` are the two fixes (CamCraftLabs#565), and `timeline.delete` takes back one that
/// the check after does not accept. `select.set` and `view.fit` only select and frame the faces
/// of a clicked finding (SolidCraft applies a run's last `view.fit` after the run, its
/// `docs/plugins.md`, "View commands"). `file.export_step` is in the `file` command group, the
/// only group asked for. `model.edges` reads the direction of a picked edge (CamCraftLabs#570).
/// **Make mold** (CamCraftLabs#576) runs the commands of `mold make`'s script
/// (`mold::make_script::COMMANDS` but `solid.draft`, which is above).
pub const COMMANDS: [&str; 16] = [
    "inspect.measure",
    "file.export_step",
    "model.faces",
    "model.edges",
    "select.set",
    "view.fit",
    "solid.draft",
    "solid.fillet",
    "timeline.delete",
    "solid.scale",
    "solid.box",
    "solid.combine",
    "solid.cylinder",
    "solid.sphere",
    "solid.extrude",
    "solid.split_body",
];
/// The summary of the install dialog and the plugin's card. SolidCraft 0.60.2 takes at most 240
/// printable characters on one line (`craft-plugin` `validate`).
pub const DESCRIPTION: &str = "Checks whether the open design can be molded: draft, undercuts, walls, corners, ribs and bosses, each finding on its faces. Buttons add draft, round corners or make the mold. Runs on your computer; no network access.";
/// The ribbon tab of the Check button: a Design tab that SolidCraft 0.60.2's `docs/plugins.md`
/// lists ("Menu and ribbon entries"), the machinability plugin's.
pub const RIBBON_TAB: &str = "Inspect";
/// The ribbon button's short label.
pub const RIBBON_LABEL: &str = "Moldability";
/// Each entry's human name and what it does, in manifest order. The name is the schema `title`
/// (the Plugins-menu row and the dialog title); the text is the schema `description`, which
/// agents read in `plugin.tools`. "Panel only" entries are the ones only the panel calls.
pub const ENTRIES: [(&str, &str, &str); 8] = [
    (
        "check",
        "Check moldability",
        "Checks whether the open design can be molded (draft, undercuts, walls, corners, ribs, bosses) and shows the findings in the Moldability panel.",
    ),
    // The panel's Export report button (CamCraftLabs#574).
    (
        "export-report",
        "Export a shop report",
        "Panel only: checks the design again and writes a shop report to moldability-report.md in the approved folder.",
    ),
    (
        "show",
        "Show a finding",
        "Panel only: selects and frames the faces of the clicked finding.",
    ),
    (
        "settings",
        "Settings",
        "Panel only: opens the check settings (process, material, pull, parting plane, texture).",
    ),
    (
        "fix-draft",
        "Fix draft",
        "Adds the missing draft about the parting plane to the faces of the draft findings (or of finding `finding`). One undo step.",
    ),
    (
        "fix-corners",
        "Round corners",
        "Rounds the corners of the corner findings (or of finding `finding`): sharp inside corners with the rule's radius, and the outside corners behind them with the inside radius plus the wall. One undo step.",
    ),
    (
        "make-mold",
        "Make mold",
        "Makes the mold of `mold make` (sprue, runner, gate, vents, ejector and dowel holes) for a design of one body, with the check settings, `machine` and `gate` (edge by default; fan, tab or tunnel; pin makes a three-plate mold with its runner on a second plane), and splits it at the parting plane. A mold that does not fit the machine is refused with the reason. One undo step.",
    ),
    (
        "changed",
        "Mark the check out of date",
        "Runs by itself after each design change and marks the panel's check as out of date; it changes nothing.",
    ),
];
/// Budgets of one run, the machinability plugin's: fuel at SolidCraft's default ceiling, and
/// memory above SolidCraft's default 128 MiB for the STEP reader on larger designs
/// (docs/decisions/315-plugin-memory.md). `check` is a job, so it may run up to SolidCraft's
/// fixed ten minutes.
pub const FUEL: u64 = 100_000_000_000;
pub const MEMORY_MIB: u64 = 512;

/// The name and text of entry `name` in [`ENTRIES`].
pub fn entry_text(name: &str) -> Option<(&'static str, &'static str)> {
    ENTRIES
        .iter()
        .find(|(n, _, _)| *n == name)
        .map(|(_, title, text)| (*title, *text))
}

fn named(name: &str, mut schema: Value) -> Result<Value, String> {
    let (title, text) = entry_text(name).ok_or_else(|| format!("entry `{name}` has no name"))?;
    schema["title"] = json!(title);
    schema["description"] = json!(text);
    Ok(schema)
}

fn fix_schema() -> Value {
    json!({"type": "object", "additionalProperties": true, "properties": {
        "finding": {"type": "integer", "title": "Finding number (0 = every finding of this kind)",
                    "minimum": 0, "default": 0}
    }})
}

fn event_schema() -> Value {
    json!({"type": "object", "additionalProperties": true, "properties": {}})
}

/// The whole manifest of version `version`.
pub fn manifest(version: &str) -> Result<Value, String> {
    let entries = vec![
        // No entry `label`: SolidCraft 0.60.2's `plugin check` allows one only on an import or
        // export entry; the ribbon slot's label names the button.
        json!({"name": "check", "effect": "edit", "job": true,
         "input_schema": named("check", options::check_schema()?)?,
         "slots": [{"kind": "ribbon", "name": RIBBON_TAB, "label": RIBBON_LABEL}]}),
        // Checks again and writes the shop report to the approved folder (CamCraftLabs#574).
        json!({"name": "export-report", "effect": "edit", "job": true,
         "input_schema": named("export-report", event_schema())?}),
        json!({"name": "show", "effect": "edit", "input_schema": named("show", event_schema())?}),
        json!({"name": "settings", "effect": "read",
         "input_schema": named("settings", event_schema())?}),
        json!({"name": "fix-draft", "effect": "edit", "job": true,
         "input_schema": named("fix-draft", fix_schema())?}),
        json!({"name": "fix-corners", "effect": "edit", "job": true,
         "input_schema": named("fix-corners", fix_schema())?}),
        json!({"name": "make-mold", "effect": "edit", "job": true,
         "input_schema": named("make-mold", options::check_schema()?)?}),
        json!({"name": "changed", "effect": "read", "model_group": false,
         "input_schema": named("changed", event_schema())?}),
    ];
    Ok(json!({
        "id": ID,
        "name": NAME,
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
