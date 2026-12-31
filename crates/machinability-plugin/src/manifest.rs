//! The plugin's manifest, `plugin.json`, made from the same definitions as the code (the dialog
//! in options.rs, the panel in report.rs), so the two cannot drift. Provenance: the fields are
//! SolidCraft's manifest as its `docs/plugins.md` and plugin guide describe it (v0.60.2).

use crate::text::t;
use crate::{WORK_GRANT, options, report, ways};
use serde_json::{Value, json};

mod entries;
pub use entries::*;

/// The plugin's id: its folder name and the prefix of its commands (`machinability.rate`).
pub const ID: &str = "machinability";
/// The plugin's name as SolidCraft lists it, and in the foot of the saved report.
pub const NAME: &str = "Machinability";
/// The repository its releases come from (CamCraftLabs#222).
pub const UPDATES_REPO: &str = "mkinney/solidcraft-machinability";
/// The SolidCraft release the plugin is tested with, and the oldest it runs on: it promises only what is
/// tested (CamCraftLabs#1338).
pub const MIN_HOST_VERSION: &str = plugin_panel::host::SOLIDCRAFT;
/// The SolidCraft commands the plugin calls; nothing else is allowed to it. The ones that change
/// the design are the "Apply fix" entries': `solid.fillet` (CamCraftLabs#264), and
/// `solid.cylinder`, `solid.offset_face` and `timeline.edit` for the holes and radii
/// (CamCraftLabs#312) and the corner reliefs (`solid.cylinder`, CamCraftLabs#1285), which read the feature of a radius with `inspect.face_kernel_info` and
/// `timeline.inspect`. **Show jaws** (CamCraftLabs#1085) draws the fixture bodies of the jaws:
/// `solid.box`, `solid.cylinder`, `solid.combine`, `solid.move`, `solid.remove` and
/// `appearance.assign`. `component.list` tells the copies of a part from the part itself, so that
/// each part is rated once, and says where a moved part is (CamCraftLabs#1446). None of these is in a command group (SolidCraft 0.60.2 `plugin.rs`
/// `command_group`), so `file` stays the only group asked for. `view.fit` frames the faces a
/// click in the panel selects (CamCraftLabs#309): SolidCraft applies a run's last `view.fit`
/// after the run (its `docs/plugins.md`, "View commands"). `storage.get` and `storage.set` read
/// and write the plugin's own data in the open design, the pass/fail requirement
/// (CamCraftLabs#398, `storage@0.1`) and the machining intent (CamCraftLabs#396); they are in no
/// command group either, and reach no other plugin's data.
/// `timeline.add` tests a corner fix's fillet, and makes it, or an offset of the walls, for a part in
/// a moved component (CamCraftLabs#1446), and `timeline.delete` only takes back a
/// fillet or the reliefs that the same run made: each test, and the fix when the check after it
/// fails (CamCraftLabs#461, partial.rs; CamCraftLabs#1285). `timeline.redefine` turns the Fillet feature of a round outside
/// edge into a Chamfer feature of the same edges (CamCraftLabs#573); it is in no command group
/// either, and the slot fix of CamCraftLabs#573 is a `solid.offset_face`.
pub const COMMANDS: [&str; 22] = [
    "inspect.measure",
    "file.export_step",
    "component.list",
    "solid.box",
    "solid.combine",
    "solid.move",
    "solid.remove",
    "appearance.assign",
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
pub fn description() -> &'static str {
    t("plugin.description")
}
/// The ribbon tab of the Rate and Fix buttons: one of the Design tab names that SolidCraft 0.60.2's
/// `docs/plugins.md` lists ("Menu and ribbon entries"), so the buttons are in a Machinability
/// group of that tab and not in the Plugins tab.
pub const RIBBON_TAB: &str = "Inspect";
/// The short labels of the ribbon buttons (CamCraftLabs#309, #1505: "Check part", "Fix corners"); the
/// Plugins menu and the dialogs keep the entries' full names. Every entry SolidCraft gives a
/// button in the Model tab's Plugins group has one here: without a ribbon slot label the button
/// shows the entry's id (CamCraftLabs#384: "fix-finding"), and SolidCraft 0.60.2 refuses an
/// entry `label` on a command entry (`docs/plugins.md`, "Button and menu labels").
///
/// `fix-finding` has none: it needs a finding's number, which the panel never shows, so its press in the
/// ribbon could only fail (CamCraftLabs#1498). It is for scripts and agents.
pub const RIBBON_LABELS: [(&str, &str); 3] = [
    ("settings", "ribbon.rate"),
    ("fix", "ribbon.fix"),
    (crate::intent::EDIT_ENTRY, "ribbon.intent-edit"),
];
/// The name and text of entry `name` in [`ENTRIES`].
pub fn entry_text(name: &str) -> Option<(&'static str, &'static str)> {
    ENTRIES
        .iter()
        .find(|(n, _, _)| *n == name)
        .map(|(_, title, text)| (t(title), t(text)))
}

/// `schema` with the title and description of entry `name`.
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

/// The schema of an entry without fields. A press in the ribbon or in the Plugins menu runs it at
/// once: its dialog would only ask for OK (SolidCraft v0.75.0 `docs/plugins.md`).
fn event_schema() -> Value {
    json!({"type": "object", "additionalProperties": true, "properties": {},
        "x-solidcraft-dialog": false})
}

/// The ribbon slot of entry `name`: a button in [`RIBBON_TAB`] with its short label.
fn ribbon(name: &str) -> Result<Value, String> {
    let label = RIBBON_LABELS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, l)| t(l))
        .ok_or_else(|| format!("entry `{name}` has no ribbon label"))?;
    Ok(json!([{"kind": "ribbon", "name": RIBBON_TAB, "label": label}]))
}

/// The whole manifest of version `version`.
pub fn manifest(version: &str) -> Result<Value, String> {
    let mut entries = vec![
        // No slot: the form that SolidCraft opens for a button of its own has the defaults, and Run
        // saves them over what the user chose (CamCraftLabs#1546). The panel names the entry, so SolidCraft
        // leaves it out of its menus too; **Check part** in the ribbon is the button of `settings`.
        json!({"name": "rate", "effect": "edit", "job": true,
         "input_schema": settings_form(named("rate", options::rate_schema()?)?)}),
        json!({"name": "show", "effect": "edit", "input_schema": named("show", event_schema())?}),
        json!({"name": "settings", "effect": "read",
         "input_schema": iconed("settings", named("settings", event_schema())?),
         "slots": ribbon("settings")?}),
        json!({"name": "changed", "effect": "read", "model_group": false,
         "input_schema": named("changed", event_schema())?}),
        // Apply fix (CamCraftLabs#264): edits the design, as one undo step.
        json!({"name": "fix", "effect": "edit", "job": true,
         "input_schema": iconed("fix", named("fix", options::fix_schema())?),
         "slots": ribbon("fix")?}),
    ];
    for name in PANEL_ENTRIES {
        // The fixes, the report and the other sides are jobs (a fillet and a new rating may take long,
        // and a job can be cancelled); the list and the log are quick.
        let long = ["report-save", crate::other_sides::ENTRY];
        let job = name.starts_with("fix-") || long.contains(&name);
        // The two save buttons are in the workspace ribbon (CamCraftLabs#1505), so each has an
        // icon of its own.
        let schema = named(name, event_schema())?;
        let schema = if name == "report-save" || name == "log-save" {
            iconed(name, schema)
        } else {
            schema
        };
        entries.push(json!({"name": name, "effect": "edit", "job": job,
         "input_schema": schema}));
    }
    // The hole and radius fixes (CamCraftLabs#312): one tool entry for scripts and agents, and one
    // that **Fix this** and **Fix chosen** call for each.
    entries.push(
        json!({"name": crate::fixmore::TOOL_ENTRY, "effect": "edit", "job": true,
     "input_schema": named(crate::fixmore::TOOL_ENTRY, crate::fixmore::schema())?}),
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
    // **Intent** in the Inspect tab and **Edit intent** in the workspace (CamCraftLabs#396): open the
    // `set-intent` dialog filled with the design's intent, which that dialog alone cannot do.
    entries.push(json!({"name": crate::intent::EDIT_ENTRY, "effect": "read",
     "input_schema": iconed(crate::intent::EDIT_ENTRY,
         named(crate::intent::EDIT_ENTRY, event_schema())?),
     "slots": ribbon(crate::intent::EDIT_ENTRY)?}));
    // **Confirm threads** (CamCraftLabs#616): writes the design's storage and rates again.
    entries.push(
        json!({"name": crate::tapped::ENTRY, "effect": "edit", "job": true,
     "input_schema": iconed(crate::tapped::ENTRY,
         named(crate::tapped::ENTRY, crate::tapped::schema())?)}),
    );
    // **Show jaws** (CamCraftLabs#1085): draws the vise jaws of the ways to hold round the part
    // as fixture bodies, in one undo step; a ribbon button and an entry a script calls.
    entries.push(
        json!({"name": crate::jaws::ENTRY, "effect": "edit", "job": true,
     "input_schema": iconed(crate::jaws::ENTRY,
         named(crate::jaws::ENTRY, crate::jaws::schema()?)?)}),
    );
    // **Make it** (CamCraftLabs#1295): rates the design and makes its page; `make-it-ask` opens the
    // dialog with the last answers. Neither has a button in the Model tab's Plugins group.
    entries.push(
        json!({"name": crate::make_it::ENTRY, "effect": "edit", "job": true,
     "model_group": false,
     "input_schema": named(crate::make_it::ENTRY, crate::make_it::schema())?}),
    );
    entries.push(
        json!({"name": crate::make_it::ASK_ENTRY, "effect": "read", "model_group": false,
     "input_schema": named(crate::make_it::ASK_ENTRY, event_schema())?}),
    );
    // The fixes that **Fix this** and **Fix chosen** call have no button of their own, so SolidCraft would
    // list them in its menus, where a press has no row to fix (CamCraftLabs#1498). Nor has `fix-finding`.
    let called = HOLE_BUTTONS.iter().map(|(e, _)| *e);
    let inner = [crate::fixmore::TOOL_ENTRY, ways::DIAGONAL];
    let called: Vec<&str> = called.chain(inner).collect();
    // What the workspace's ribbon has needs no second button in the Model tab, where it would show
    // its id; one with a label of its own keeps it.
    let ribbon = WORKSPACES.iter().flat_map(|w| w.groups);
    let ribbon: Vec<&str> = ribbon.flat_map(|(_, e)| e.iter().copied()).collect();
    for e in &mut entries {
        let is_in = |all: &[&str]| e["name"].as_str().is_some_and(|n| all.contains(&n));
        let (ours, inner) = (is_in(&ribbon), is_in(&called));
        if inner {
            e["host_ui"] = json!(false);
        }
        if ours && e.get("slots").is_none() {
            e["model_group"] = json!(false);
        }
    }
    Ok(json!({
        "id": ID,
        "name": NAME,
        "version": version,
        "description": description(),
        "min_host_version": MIN_HOST_VERSION,
        "updates": {"github": UPDATES_REPO},
        "capabilities": ["commands@0.2", "ui@0.1", "user-storage@0.1", "design@0.1", "forms@0.1", "storage@0.1"],
        "runtime": {
            "module": format!("{ID}.wasm"),
            "data_format": DATA_FORMAT,
            "commands": COMMANDS,
            "entries": entries,
            // Each has its own fuel (src/lists.rs). An entry of its own would be the 33rd, one more than
            // SolidCraft takes; `intent` only reads, as a listener must.
            "listeners": [{"entry": "changed", "on": ["design.changed"]},
                          {"entry": crate::intent::KEY, "on": ["design.changed"]}],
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
