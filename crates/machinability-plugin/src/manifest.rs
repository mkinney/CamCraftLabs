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
/// The SolidCraft commands the plugin calls; nothing else is allowed to it. `solid.fillet` is
/// the one that changes the design: the "Apply fix" entries (CamCraftLabs#264).
pub const COMMANDS: [&str; 5] = [
    "inspect.measure",
    "file.export_step",
    "model.faces",
    "select.set",
    "solid.fillet",
];
/// The panel's fix buttons, each an entry: the finding clicked last, its group, or all.
pub const FIX_BUTTONS: [(&str, &str); 3] = [
    ("fix-row", "Round this corner"),
    ("fix-like", "Round all like this"),
    ("fix-all", "Round all sharp corners"),
];
/// Budgets of one run. Fuel is at SolidCraft's default ceiling (100,000,000,000), so installing
/// asks for no more fuel than a plugin gets anyway; `rate` is a job, so it may run up to
/// SolidCraft's fixed ten minutes.
pub const FUEL: u64 = 100_000_000_000;
/// Memory, above SolidCraft's default ceiling of 128 MiB, which the demo part of
/// CamCraftLabs#267 crossed (CamCraftLabs#315): about twice the larger peak that CI measures
/// on the demo part and on a part of about 500 faces (`plugin_ci.py usage` fails when a peak
/// passes half of it). Install shows the request and the user approves it.
pub const MEMORY_MIB: u64 = 512;

fn event_schema() -> Value {
    json!({"type": "object", "additionalProperties": true, "properties": {}})
}

fn changed_schema() -> Value {
    let mut s = event_schema();
    s["title"] = json!("Is the machinability rating current?");
    s
}

/// The whole manifest of version `version`.
pub fn manifest(version: &str) -> Result<Value, String> {
    let mut entries = vec![
        // No entry `label`: SolidCraft 0.60.2's `plugin check` allows one only on an
        // import or export entry. The ribbon slot's label names the button; the
        // schema's `title` names the Plugins menu row and the dialog.
        json!({"name": "rate", "effect": "edit", "job": true,
         "input_schema": options::rate_schema()?,
         "slots": [{"kind": "ribbon", "name": "Inspect", "label": "Rate machinability"}]}),
        json!({"name": "show", "effect": "edit", "input_schema": event_schema()}),
        json!({"name": "settings", "effect": "read", "input_schema": event_schema()}),
        json!({"name": "changed", "effect": "read", "model_group": false,
         "input_schema": changed_schema()}),
        // Apply fix (CamCraftLabs#264): edits the design, as one undo step.
        json!({"name": "fix", "effect": "edit", "job": true,
         "input_schema": options::fix_schema(),
         "slots": [{"kind": "ribbon", "name": "Inspect", "label": "Round sharp inside corners"}]}),
    ];
    for (name, title) in FIX_BUTTONS {
        let mut schema = event_schema();
        schema["title"] = json!(title);
        entries.push(json!({"name": name, "effect": "edit", "job": true, "input_schema": schema}));
    }
    Ok(json!({
        "id": ID,
        "name": "Machinability",
        "version": version,
        "description": "Rates how easy the open design is to mill on a 3-axis mill: a score, the setups and each finding with its faces; rounds sharp inside corners to the tool. CamCraftLabs machinability checks; no network.",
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
