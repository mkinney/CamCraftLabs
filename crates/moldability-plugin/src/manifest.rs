//! The plugin's manifest, `plugin.json`, made from the same definitions as the code (the dialog
//! in options.rs, the panel in report.rs), so the two cannot drift. Provenance: the fields are
//! SolidCraft's manifest as its `docs/plugins.md` and plugin guide describe it (v0.60.2), laid
//! out as the machinability plugin's (CamCraftLabs#220).

use crate::text::t;
use crate::{STEP_FILE, WORK_GRANT, options, report};
use serde_json::{Value, json};

/// The plugin's id: its folder name and the prefix of its commands (`moldability.check`).
pub const ID: &str = "moldability";
/// The plugin's name (CamCraftLabs#371: "Moldability", so it does not collide with another
/// author's mold-maker plugin).
pub const NAME: &str = "Moldability";
/// The repository its releases come from (CamCraftLabs#371).
pub const UPDATES_REPO: &str = "mkinney/solidcraft-moldability";
/// The SolidCraft release the plugin is tested with, and the oldest it runs on: it promises only what is
/// tested (CamCraftLabs#1338).
pub const MIN_HOST_VERSION: &str = plugin_panel::host::SOLIDCRAFT;
/// The SolidCraft commands the plugin calls; nothing else is allowed to it. `solid.draft` and
/// `solid.fillet` are the two fixes (CamCraftLabs#565), and `timeline.delete` takes back one that
/// the check after does not accept. `select.set` and `view.fit` only select and frame the faces
/// of a clicked finding (SolidCraft applies a run's last `view.fit` after the run, its
/// `docs/plugins.md`, "View commands"). `file.export_step` is in the `file` command group, the
/// only group asked for. `model.edges` reads the direction of a picked edge (CamCraftLabs#570).
/// **Make mold** (CamCraftLabs#576) runs the commands of `mold make`'s script
/// (`mold::make_script::COMMANDS` but `solid.draft`, which is above).
/// `model.mesh` is read by `check-part`, which writes no STEP file, and so is `component.list`:
/// whether the component of a part is moved or turned (CamCraftLabs#1321), and which bodies are
/// copies. The fixes and Make mold read it for the place of the part (frame.rs, CamCraftLabs#1382).
pub const COMMANDS: [&str; 18] = [
    "inspect.measure",
    "file.export_step",
    "model.faces",
    "model.edges",
    "model.mesh",
    "component.list",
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
pub fn description() -> &'static str {
    t("plugin.description")
}
/// The ribbon tab of the button that opens the form of the check: a Design tab that SolidCraft 0.60.2's `docs/plugins.md`
/// lists ("Menu and ribbon entries"), the machinability plugin's.
pub const RIBBON_TAB: &str = "Inspect";
/// The ribbon button's short label: the plugin's name, the same in every language.
pub const RIBBON_LABEL: &str = "Moldability";
/// Each entry with the text ids of its human name and of what it does, in manifest order. The name
/// is the schema `title` (the Plugins-menu row and the dialog title); the text is the schema
/// `description`, which agents read in `plugin.tools`. "Panel only" entries are the ones only the
/// panel calls.
pub const ENTRIES: [(&str, &str, &str); 17] = [
    ("check", "entry.check.title", "entry.check.text"),
    (
        "check-part",
        "entry.check-part.title",
        "entry.check-part.text",
    ),
    (
        "check-mold",
        "entry.check-mold.title",
        "entry.check-mold.text",
    ),
    (
        "export-report",
        "button.export-report",
        "entry.export-report.text",
    ),
    ("show", "entry.show.title", "entry.show.text"),
    ("show-all", "entry.show-all.title", "entry.show-all.text"),
    ("settings", "entry.settings.title", "entry.settings.text"),
    ("fix-draft", "entry.fix-draft.title", "entry.fix-draft.text"),
    (
        "fix-corners",
        "entry.fix-corners.title",
        "entry.fix-corners.text",
    ),
    ("make-mold", "entry.make-mold.title", "entry.make-mold.text"),
    // The tab Fix (CamCraftLabs#1386).
    ("step-fix", "entry.step-fix.title", "entry.step-fix.text"),
    ("step-back", "entry.step-back.title", "entry.step-back.text"),
    ("step-next", "entry.step-next.title", "entry.step-next.text"),
    ("step-why", "entry.step-why.title", "entry.step-why.text"),
    (
        "step-other",
        "entry.step-other.title",
        "entry.step-other.text",
    ),
    ("changed", "entry.changed.title", "entry.changed.text"),
    ("leave", "entry.leave.title", "entry.leave.text"),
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
        .map(|(_, title, text)| (t(title), t(text)))
}

fn named(name: &str, mut schema: Value) -> Result<Value, String> {
    let (title, text) = entry_text(name).ok_or_else(|| format!("entry `{name}` has no name"))?;
    schema["title"] = json!(title);
    schema["description"] = json!(text);
    Ok(schema)
}

/// `schema` with the icon of entry `name` (CamCraftLabs#1505): a file of the package, in
/// SolidCraft's icon SVG subset and palette (tests/icons.rs holds the rules). Every ribbon button
/// of the plugin has one; without it, all of them show the generic plugin icon.
fn iconed(name: &str, mut schema: Value) -> Value {
    schema["x-solidcraft-icon"] = json!(format!("icons/{name}.svg"));
    schema
}

/// `schema` as the form that **Settings** opens and fills with what is saved (CamCraftLabs#1505): its
/// title is that of `settings`, because SolidCraft puts the title of the entry that a form runs over it.
fn settings_form(mut schema: Value) -> Value {
    schema["title"] = json!(t("entry.settings.title"));
    schema
}

fn fix_schema() -> Value {
    json!({"type": "object", "additionalProperties": true, "properties": {
        "finding": {"type": "integer", "title": t("field.finding"),
                    "minimum": 0, "default": 0}
    }})
}

/// The parameters of `check-part` (check_part.rs). They are for a caller, not for a dialog.
fn part_schema() -> Result<Value, String> {
    // The fields of a silicone mold, for the process `resin-silicone` (CamCraftLabs#961).
    let mut silicone = serde_json::Map::new();
    crate::silicone::add(&mut silicone)?;
    let mut schema = json!({"type": "object", "additionalProperties": false, "properties": {
        "process": {"type": "string", "title": t("field.process")},
        "material": {"type": "string", "title": t("field.material")},
        "pull": {"type": "string", "title": t("field.pull")},
        "parting": {"type": "number", "title": t("field.check_part.parting")},
        "side_actions": {"type": "string", "title": t("field.side_actions")},
        "bodies": {"type": "array", "items": {"type": "string"},
                   "title": t("field.check_part.bodies")}
    }});
    if let Some(props) = schema["properties"].as_object_mut() {
        props.extend(silicone);
    }
    Ok(schema)
}

/// The parameters of `check-mold` (check_mold.rs): the bodies of a silicone mold by their names.
fn mold_schema() -> Value {
    let names = |title: &'static str| json!({"type": "array", "items": {"type": "string"}, "title": t(title)});
    json!({"type": "object", "additionalProperties": false, "properties": {
        "master": {"type": "string", "title": t("field.check_mold.master")},
        "silicone": names("field.check_mold.silicone"),
        "inserts": names("field.check_mold.inserts"),
        "shell": names("field.check_mold.shell"),
        "shell_pulls": names("field.check_mold.shell_pulls"),
        "part": {"type": "string", "title": t("field.check_mold.part")},
        "shrink": {"type": "number", "title": t("field.check_mold.shrink")}
    }})
}

/// The schema of an entry without fields. A press in the ribbon or in the Plugins menu runs it at
/// once: its dialog would only ask for OK (SolidCraft v0.75.0 `docs/plugins.md`).
fn event_schema() -> Value {
    json!({"type": "object", "additionalProperties": true, "properties": {},
        "x-solidcraft-dialog": false})
}

/// The whole manifest of version `version`.
pub fn manifest(version: &str) -> Result<Value, String> {
    let entries = vec![
        // No slot: the form that SolidCraft opens for a button of its own has the defaults, and Run
        // saves them over what the user chose (CamCraftLabs#1546). The panel names the entry, so SolidCraft
        // leaves it out of its menus too; the button in the ribbon is that of `settings`.
        json!({"name": "check", "effect": "edit", "job": true,
         "input_schema": settings_form(named("check", options::check_schema()?)?)}),
        // For other plugins (check_part.rs): read-only, with no button on the Model tab.
        json!({"name": "check-part", "effect": "read", "job": true, "model_group": false,
         "input_schema": named("check-part", part_schema()?)?}),
        // For the plugin that built a silicone mold (check_mold.rs): read-only, with no button.
        json!({"name": "check-mold", "effect": "read", "job": true, "model_group": false,
         "input_schema": named("check-mold", mold_schema())?}),
        // Checks again and writes the shop report to the approved folder (CamCraftLabs#574). It is in
        // the ribbon of the workspace, so it needs no second button in the Model tab.
        json!({"name": "export-report", "effect": "edit", "job": true, "model_group": false,
         "input_schema": iconed("export-report", named("export-report", event_schema())?)}),
        json!({"name": "show", "effect": "edit", "input_schema": named("show", event_schema())?}),
        json!({"name": "show-all", "effect": "edit",
         "input_schema": named("show-all", event_schema())?}),
        // No entry `label`: SolidCraft 0.60.2's `plugin check` allows one only on an import or
        // export entry; the ribbon slot's label names the button.
        json!({"name": "settings", "effect": "read",
         "input_schema": iconed("settings", named("settings", event_schema())?),
         "slots": [{"kind": "ribbon", "name": RIBBON_TAB, "label": RIBBON_LABEL}]}),
        json!({"name": "fix-draft", "effect": "edit", "job": true,
         "input_schema": named("fix-draft", fix_schema())?}),
        json!({"name": "fix-corners", "effect": "edit", "job": true,
         "input_schema": named("fix-corners", fix_schema())?}),
        json!({"name": "make-mold", "effect": "edit", "job": true,
         "input_schema": named("make-mold", options::check_schema()?)?}),
        json!({"name": "step-fix", "effect": "edit", "job": true,
         "input_schema": named("step-fix", event_schema())?}),
        json!({"name": "step-back", "effect": "edit",
         "input_schema": named("step-back", event_schema())?}),
        json!({"name": "step-next", "effect": "edit",
         "input_schema": named("step-next", event_schema())?}),
        json!({"name": "step-why", "effect": "edit",
         "input_schema": named("step-why", event_schema())?}),
        json!({"name": "step-other", "effect": "edit",
         "input_schema": named("step-other", event_schema())?}),
        json!({"name": "changed", "effect": "read", "model_group": false,
         "input_schema": named("changed", event_schema())?}),
        // SolidCraft runs it as the user leaves the workspace; a press in a menu would only hide the
        // panel (CamCraftLabs#1498).
        json!({"name": "leave", "effect": "read", "host_ui": false,
         "input_schema": named("leave", event_schema())?}),
    ];
    Ok(json!({
        "id": ID,
        "name": NAME,
        "version": version,
        "description": description(),
        "min_host_version": MIN_HOST_VERSION,
        "updates": {"github": UPDATES_REPO},
        "capabilities": ["commands@0.2", "ui@0.1", "user-storage@0.1", "design@0.1", "forms@0.1"],
        "runtime": {
            "module": format!("{ID}.wasm"),
            "commands": COMMANDS,
            "entries": entries,
            // Each has its own fuel (src/lists.rs). `leave` only reads, as a listener must, and an event of
            // the design names no workspace.
            "listeners": [{"entry": "changed", "on": ["design.changed"]},
                          {"entry": "leave", "on": ["design.changed"]}],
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
