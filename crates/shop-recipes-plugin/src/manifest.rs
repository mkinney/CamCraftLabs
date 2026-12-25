//! The plugin's manifest, `plugin.json`, made from the same definitions as the code: one entry per
//! recipe. Provenance: the fields are SolidCraft's manifest as its `docs/plugins.md` describes it
//! (v0.67.0), laid out as the other plugins' manifests (CamCraftLabs#220, #742).

use crate::panel;
use crate::text::t;
use crate::things;
use serde_json::{Value, json};

/// The plugin's id: its folder name and the prefix of its commands (`shop-recipes.hinge`).
pub const ID: &str = "shop-recipes";
/// The repository its releases will come from; SolidCraft looks there for updates.
pub const UPDATES_REPO: &str = "mkinney/solidcraft-shop-recipes";
/// The entries' icon, a file of the package.
pub const ICON: &str = "icons/shop-recipes.svg";
/// The SolidCraft release the plugin is built and tested against.
pub const MIN_HOST_VERSION: &str = "0.67.0";
/// The folder the user approves for the pages. The plugin writes there and reads nothing.
pub const PAGE_GRANT: &str = "folder-for-the-recipe-pages";
/// The SolidCraft commands the plugin may call: to draw (`parameters.add`, `sketch.*`, `solid.*`,
/// `body.rename`, `appearance.assign`), to turn the drawing (`parameters.change`) and to check it
/// (`parameters.list`, `inspect.*`). None is in a permission group. A recipe that needs another
/// command adds it here.
pub const COMMANDS: [&str; 16] = [
    "parameters.list",
    "parameters.add",
    "parameters.change",
    "sketch.create",
    "sketch.line",
    "sketch.arc.three_point",
    "sketch.circle.center",
    "sketch.finish",
    "solid.extrude",
    "solid.mirror",
    "solid.cylinder",
    "solid.move",
    "solid.pattern.rectangular",
    "body.rename",
    "appearance.assign",
    "inspect.measure",
];
/// The command that measures gaps, listed apart because only the check calls it.
pub const CHECK_COMMAND: &str = "inspect.clearance";
/// A run's limits, within SolidCraft 0.67.0's default ceilings, so that the install screen has none
/// to approve.
pub const FUEL: u64 = 20_000_000_000;
pub const MEMORY_MIB: u64 = 128;
pub const DEADLINE_MS: u64 = 30_000;
pub const HOST_CALLS: u64 = 256;
/// The ribbon tab of the recipes' buttons.
pub const RIBBON_TAB: &str = "Model";

/// The whole manifest of version `version`.
pub fn manifest(version: &str) -> Value {
    let entries: Vec<Value> = things::ALL
        .iter()
        .map(|x| {
            json!({"name": x.id, "effect": "edit", "job": true,
             "input_schema": {"type": "object", "additionalProperties": true,
                "title": t(x.title), "description": t(x.text),
                "x-solidcraft-icon": ICON, "properties": (x.form)()},
             "slots": [{"kind": "ribbon", "name": RIBBON_TAB, "label": t(x.button)}]})
        })
        .collect();
    let mut commands = COMMANDS.to_vec();
    commands.push(CHECK_COMMAND);
    json!({
        "id": ID,
        "name": t("plugin.name"),
        "version": version,
        "description": t("plugin.description"),
        "min_host_version": MIN_HOST_VERSION,
        "updates": {"github": UPDATES_REPO},
        "capabilities": ["commands@0.2", "ui@0.1", "forms@0.1"],
        "runtime": {
            "module": format!("{ID}.wasm"),
            "commands": commands,
            "limits": {"fuel": FUEL, "memory_mib": MEMORY_MIB, "deadline_ms": DEADLINE_MS,
                       "host_calls": HOST_CALLS},
            "entries": entries,
            "permissions": {"files": [{"name": PAGE_GRANT, "read": false, "write": true}]},
            "ui": panel::declarations(),
        }
    })
}
