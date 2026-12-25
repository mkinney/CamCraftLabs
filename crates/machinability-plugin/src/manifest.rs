//! The plugin's manifest, `plugin.json`, made from the same definitions as the code (the dialog
//! in options.rs, the panel in report.rs), so the two cannot drift. Provenance: the fields are
//! SolidCraft's manifest as its `docs/plugins.md` and plugin guide describe it (v0.60.2).

use crate::text::t;
use crate::{WORK_GRANT, options, report};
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
/// (CamCraftLabs#312) and the corner reliefs (`solid.cylinder`, CamCraftLabs#1285), which read the feature of a radius with `inspect.face_kernel_info` and
/// `timeline.inspect`. **Show jaws** (CamCraftLabs#1085) draws the fixture bodies of the jaws:
/// `solid.box`, `solid.cylinder`, `solid.combine`, `solid.move`, `solid.remove` and
/// `appearance.assign`, and `file.export` rates a design whose fixtures are left out of the
/// rating. None of these is in a command group (SolidCraft 0.60.2 `plugin.rs`
/// `command_group`), so `file` stays the only group asked for. `view.fit` frames the faces a
/// click in the panel selects (CamCraftLabs#309): SolidCraft applies a run's last `view.fit`
/// after the run (its `docs/plugins.md`, "View commands"). `storage.get` and `storage.set` read
/// and write the plugin's own data in the open design, the pass/fail requirement
/// (CamCraftLabs#398, `storage@0.1`) and the machining intent (CamCraftLabs#396); they are in no
/// command group either, and reach no other plugin's data.
/// `timeline.add` only tests a corner fix's fillet, and `timeline.delete` only takes back a
/// fillet or the reliefs that the same run made: each test, and the fix when the check after it
/// fails (CamCraftLabs#461, partial.rs; CamCraftLabs#1285). `timeline.redefine` turns the Fillet feature of a round outside
/// edge into a Chamfer feature of the same edges (CamCraftLabs#573); it is in no command group
/// either, and the slot fix of CamCraftLabs#573 is a `solid.offset_face`.
pub const COMMANDS: [&str; 22] = [
    "inspect.measure",
    "file.export_step",
    "file.export",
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
/// Each entry with the text ids of its human name and of what it does, in manifest order. The name is the schema `title`:
/// the Plugins-menu row and the dialog title (SolidCraft 0.60.2 refuses an entry `label` on a
/// command entry); the text is the schema `description`, which agents read in `plugin.tools`.
/// "Panel only" entries are the ones only the docked panel calls: SolidCraft leaves them out of
/// the Plugins menu and the Model tab's Plugins group. The entries that CamCraftLabs#307 lists have
/// its names, except `fix`: it rounds every sharp corner unless its dialog says otherwise
/// (CamCraftLabs#309), so "Fix this corner" would be wrong for it.
pub const ENTRIES: [(&str, &str, &str); 28] = [
    ("rate", "entry.rate.title", "entry.rate.text"),
    ("show", "entry.show.title", "entry.show.text"),
    ("settings", "entry.settings.title", "entry.settings.text"),
    ("changed", "entry.changed.title", "entry.changed.text"),
    ("fix", "entry.fix.title", "entry.fix.text"),
    ("fix-row", "entry.fix-row.title", "entry.fix-row.text"),
    ("fix-like", "entry.fix-like.title", "entry.fix-like.text"),
    ("fix-all", "entry.fix-all.title", "entry.fix-all.text"),
    // The panel's corner relief buttons (CamCraftLabs#1285).
    (
        "fix-relieve-diagonal",
        "entry.fix-relieve-diagonal.title",
        "entry.fix-relieve-diagonal.text",
    ),
    (
        "fix-relieve-side",
        "entry.fix-relieve-side.title",
        "entry.fix-relieve-side.text",
    ),
    ("show-all", "entry.show-all.title", "entry.show-all.text"),
    ("log-save", "entry.log-save.title", "entry.log-save.text"),
    // The panel's Export report button (CamCraftLabs#574).
    (
        "report-save",
        "entry.report-save.title",
        "entry.report-save.text",
    ),
    (
        "fix-finding",
        "entry.fix-finding.title",
        "entry.fix-finding.text",
    ),
    (
        "fix-through",
        "entry.fix-through.title",
        "entry.fix-through.text",
    ),
    (
        "fix-shorten",
        "entry.fix-shorten.title",
        "entry.fix-shorten.text",
    ),
    (
        "fix-smaller-drill",
        "entry.fix-smaller-drill.title",
        "entry.fix-smaller-drill.text",
    ),
    (
        "fix-larger-drill",
        "entry.fix-larger-drill.title",
        "entry.fix-larger-drill.text",
    ),
    (
        "fix-grow-radius",
        "entry.fix-grow-radius.title",
        "entry.fix-grow-radius.text",
    ),
    (
        "fix-chamfer-edge",
        "entry.fix-chamfer-edge.title",
        "entry.fix-chamfer-edge.text",
    ),
    (
        "fix-widen-slot",
        "entry.fix-widen-slot.title",
        "entry.fix-widen-slot.text",
    ),
    (
        "set-intent",
        "entry.set-intent.title",
        "entry.set-intent.text",
    ),
    ("intent", "entry.intent.title", "entry.intent.text"),
    // The panel's Edit intent button (CamCraftLabs#396).
    (
        crate::intent::EDIT_ENTRY,
        "entry.intent-edit.title",
        "entry.intent-edit.text",
    ),
    // The panel's Confirm threads button (CamCraftLabs#616).
    (
        crate::tapped::ENTRY,
        "entry.tap-confirm.title",
        "entry.tap-confirm.text",
    ),
    // The panel's Show jaws button (CamCraftLabs#1085).
    (
        crate::jaws::ENTRY,
        "entry.show-jaws.title",
        "entry.show-jaws.text",
    ),
    // The Make it page, and the panel's button for its dialog (CamCraftLabs#1295).
    (
        crate::make_it::ENTRY,
        "entry.make-it.title",
        "entry.make-it.text",
    ),
    (
        crate::make_it::ASK_ENTRY,
        "entry.make-it-ask.title",
        "entry.make-it-ask.text",
    ),
];
/// The buttons at the top of the panel (here and below, the entry and the text id of the label): always there, above the rating (CamCraftLabs#309), with
/// **Edit intent** for the design's machining intent (CamCraftLabs#396), **Export report**
/// for a shop report (CamCraftLabs#574), and **Confirm threads** for the rating's tap drill
/// proposals (CamCraftLabs#616).
pub const TOP_BUTTONS: [(&str, &str); 7] = [
    ("rate", "button.rate"),
    ("fix-all", "entry.fix-all.title"),
    // Show jaws (CamCraftLabs#1085): the vise jaws of the ways to hold round the part.
    ("show-jaws", "button.show-jaws"),
    ("report-save", "button.report-save"),
    ("settings", "entry.settings.title"),
    (crate::tapped::ENTRY, "entry.tap-confirm.title"),
    (crate::intent::EDIT_ENTRY, "button.intent-edit"),
];
/// The panel's buttons of the hole and radius fixes (CamCraftLabs#312), one per
/// `machinability::holefix::Action` but the two corner reliefs, which are beside **Fix chosen**
/// ([`FIX_BUTTONS`]), each acting on the row clicked last and only on rows of
/// its own rule: `fix-<action id>`, named as the action's title.
pub const HOLE_BUTTONS: [(&str, &str); 7] = [
    ("fix-through", "entry.fix-through.title"),
    ("fix-shorten", "entry.fix-shorten.title"),
    ("fix-smaller-drill", "entry.fix-smaller-drill.title"),
    ("fix-larger-drill", "entry.fix-larger-drill.title"),
    ("fix-grow-radius", "entry.fix-grow-radius.title"),
    ("fix-chamfer-edge", "entry.fix-chamfer-edge.title"),
    ("fix-widen-slot", "entry.fix-widen-slot.title"),
];
/// The buttons above the findings: they act on the row clicked last, its group, or show every
/// rule again. `fix-row` and `fix-like` have their own words here, not their names in [`ENTRIES`]:
/// the button stands above the list whose chosen row it acts on (CamCraftLabs#309).
pub const FIX_BUTTONS: [(&str, &str); 5] = [
    ("fix-row", "button.fix-row"),
    ("fix-like", "button.fix-like"),
    // A corner relief of the chosen row's corners in place of the round (CamCraftLabs#1285).
    ("fix-relieve-diagonal", "entry.fix-relieve-diagonal.title"),
    ("fix-relieve-side", "entry.fix-relieve-side.title"),
    ("show-all", "entry.show-all.title"),
];
/// The button of the Log tab.
pub const LOG_BUTTONS: [(&str, &str); 1] = [("log-save", "entry.log-save.title")];
/// The button of the Make it tab.
pub const MAKE_BUTTONS: [(&str, &str); 1] = [(crate::make_it::ASK_ENTRY, "entry.make-it.title")];
/// The short labels of the ribbon buttons (CamCraftLabs#309: "Rate", "Fix corners"); the
/// Plugins menu and the dialogs keep the entries' full names. Every entry SolidCraft gives a
/// button in the Model tab's Plugins group has one here: without a ribbon slot label the button
/// shows the entry's id (CamCraftLabs#384: "fix-finding"), and SolidCraft 0.60.2 refuses an
/// entry `label` on a command entry (`docs/plugins.md`, "Button and menu labels").
pub const RIBBON_LABELS: [(&str, &str); 4] = [
    ("rate", "ribbon.rate"),
    ("fix", "ribbon.fix"),
    (crate::fixmore::TOOL_ENTRY, "ribbon.fix-finding"),
    (crate::intent::EDIT_ENTRY, "ribbon.intent-edit"),
];
/// The entries only the panel's buttons call, besides `show` (the click on a row).
pub const PANEL_ENTRIES: [&str; 8] = [
    "fix-row",
    "fix-like",
    "fix-all",
    "fix-relieve-diagonal",
    "fix-relieve-side",
    "show-all",
    "log-save",
    "report-save",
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
        .map(|(_, l)| t(l))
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
    // **Show jaws** (CamCraftLabs#1085): draws the vise jaws of the ways to hold round the part
    // as fixture bodies, in one undo step; a panel button and an entry a script calls.
    entries.push(
        json!({"name": crate::jaws::ENTRY, "effect": "edit", "job": true,
     "input_schema": named(crate::jaws::ENTRY, crate::jaws::schema()?)?}),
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
    Ok(json!({
        "id": ID,
        "name": "Machinability",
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
