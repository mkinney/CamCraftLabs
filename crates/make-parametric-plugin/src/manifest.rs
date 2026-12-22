//! The plugin's manifest, `plugin.json`, made from the same definitions as the code (the panel in
//! panel.rs, the texts in the catalog), so the two cannot drift. Provenance: the fields are
//! SolidCraft's manifest as its `docs/plugins.md` describes it (v0.67.0), laid out as the
//! machinability and moldability plugins' manifests (CamCraftLabs#220, #371).

use crate::panel;
use crate::text::t;
use serde_json::{Value, json};

/// The plugin's id: its folder name and the prefix of its commands (`make-parametric.scan`).
pub const ID: &str = "make-parametric";
/// The repository its releases come from; SolidCraft looks there for updates.
pub const UPDATES_REPO: &str = "mkinney/solidcraft-make-parametric";
/// The entries' icon, a file of the package (icons/, in SolidCraft's icon SVG subset and palette):
/// the ribbon button, the menu rows and the form's header show it (`docs/plugins.md`, "Icons and
/// pictures", v0.67.0).
pub const ICON: &str = "icons/make-parametric.svg";
/// The catalog key of the Workshop card's summary, which the release writes into
/// solidcraft-workshop.json (release/solidcraft-machinability/workshop.py).
pub const WORKSHOP_SUMMARY: &str = "workshop.summary";
/// The SolidCraft release the plugin is built and tested against: the first whose
/// `timeline.inspect` lists a feature's inputs and whose `sketch.inspect` names each dimension's
/// parameter (CamCraftLabs#742's API check).
pub const MIN_HOST_VERSION: &str = "0.67.0";
/// The SolidCraft commands the plugin calls; nothing else is allowed to it, and none of them is
/// in a permission group (SolidCraft's `plugin.rs` `command_group`).
/// `timeline.rename` and `timeline.group` are Tidy history's (CamCraftLabs#989; both in SolidCraft
/// 0.67.0).
pub const COMMANDS: [&str; 8] = [
    "document.inspect",
    "parameters.list",
    "sketch.inspect",
    "timeline.inspect",
    "parameters.add",
    "parameters.change",
    "timeline.rename",
    "timeline.group",
];
/// The run's limits, each within SolidCraft 0.67.0's default ceilings (craft-plugin's
/// `HostLimits`), so the install screen has none to approve. Its default fuel, 10,000,000, is used
/// up by the replies of a design of about a hundred features (CamCraftLabs#742's corpus run), and
/// by the scan of a design with about a thousand parameters (CamCraftLabs#797).
pub const FUEL: u64 = 20_000_000_000;
pub const MEMORY_MIB: u64 = 128;
pub const DEADLINE_MS: u64 = 30_000;
/// The most calls to SolidCraft that one run may make: SolidCraft's own default.
/// [`crate::MAX_DETAILS`] and [`crate::MAX_APPLY`] keep every run below it.
pub const HOST_CALLS: u64 = 256;
/// The Design ribbon tab of the Scan button: Model puts it in the Model tab's Plugins group.
pub const RIBBON_TAB: &str = "Model";
/// Each entry and the catalog keys of its title and text, in manifest order.
pub const ENTRIES: [(&str, &str, &str); 6] = [
    ("scan", "entry.scan.title", "entry.scan.text"),
    ("apply", "entry.apply.title", "entry.apply.text"),
    ("tick", "entry.tick.title", "entry.tick.text"),
    ("rename", "entry.rename.title", "entry.rename.text"),
    ("tidy", "entry.tidy.title", "entry.tidy.text"),
    (
        "tidy-apply",
        "entry.tidy_apply.title",
        "entry.tidy_apply.text",
    ),
];

fn named(name: &str, mut schema: Value) -> Result<Value, String> {
    let (_, title, text) = ENTRIES
        .iter()
        .find(|(n, _, _)| *n == name)
        .ok_or_else(|| format!("entry `{name}` has no title"))?;
    schema["title"] = json!(t(title));
    schema["description"] = json!(t(text));
    schema["x-solidcraft-icon"] = json!(ICON);
    Ok(schema)
}

fn event_schema() -> Value {
    json!({"type": "object", "additionalProperties": true, "properties": {}})
}

/// The schema of `apply`: the groups to make and their names, both optional.
pub fn apply_schema() -> Value {
    json!({"type": "object", "additionalProperties": true, "properties": {
        "groups": {"type": "array", "items": {"type": "string"}, "title": t("field.groups")},
        "names": {"type": "object", "additionalProperties": {"type": "string"},
                  "title": t("field.names")}
    }})
}

/// The schema of `rename`: the group and its new name.
pub fn rename_schema() -> Value {
    json!({"type": "object", "additionalProperties": true, "properties": {
        "group": {"type": "string", "title": t("field.group")},
        "name": {"type": "string", "title": t("field.name")}
    }})
}

/// The whole manifest of version `version`.
pub fn manifest(version: &str) -> Result<Value, String> {
    let entries = vec![
        json!({"name": "scan", "effect": "edit",
         "input_schema": named("scan", event_schema())?,
         "slots": [{"kind": "ribbon", "name": RIBBON_TAB, "label": t("ribbon.label")}]}),
        json!({"name": "apply", "effect": "edit", "input_schema": named("apply", apply_schema())?}),
        json!({"name": "tick", "effect": "edit", "input_schema": named("tick", event_schema())?}),
        json!({"name": "rename", "effect": "edit",
         "input_schema": named("rename", rename_schema())?}),
        json!({"name": "tidy", "effect": "edit", "input_schema": named("tidy", event_schema())?}),
        json!({"name": "tidy-apply", "effect": "edit",
         "input_schema": named("tidy-apply", event_schema())?}),
    ];
    Ok(json!({
        "id": ID,
        "name": t("plugin.name"),
        "version": version,
        "description": t("plugin.description"),
        "min_host_version": MIN_HOST_VERSION,
        "updates": {"github": UPDATES_REPO},
        // `design` gives the open design's id, which the kept record names (CamCraftLabs#799).
        "capabilities": ["commands@0.2", "ui@0.1", "user-storage@0.1", "design@0.1", "forms@0.1"],
        "runtime": {
            "module": format!("{ID}.wasm"),
            "commands": COMMANDS,
            "limits": {"fuel": FUEL, "memory_mib": MEMORY_MIB, "deadline_ms": DEADLINE_MS,
                       "host_calls": HOST_CALLS},
            "entries": entries,
            "ui": panel::declarations(),
        }
    }))
}
