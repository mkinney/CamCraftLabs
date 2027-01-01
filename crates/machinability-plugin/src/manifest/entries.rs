//! The entries of the manifest with their names, and the buttons of the panel (manifest.rs, report.rs
//! `LAYOUT`). Split from manifest.rs to keep each file short.
//! Provenance: our own names against SolidCraft's manifest (`docs/plugins.md`, v0.60.2).

use plugin_panel::Workspace;

/// Each entry with the text ids of its human name and of what it does, in manifest order. The name is the schema `title`:
/// the Plugins-menu row and the dialog title (SolidCraft 0.60.2 refuses an entry `label` on a
/// command entry); the text is the schema `description`, which agents read in `plugin.tools`.
/// "Panel only" entries are the ones only the docked panel calls: SolidCraft leaves them out of
/// the Plugins menu and the Model tab's Plugins group. The entries that CamCraftLabs#307 lists have
/// its names, except `fix`: it rounds every sharp corner unless its dialog says otherwise
/// (CamCraftLabs#309), so "Fix this corner" would be wrong for it.
pub const ENTRIES: [(&str, &str, &str); 32] = [
    ("rate", "entry.rate.title", "entry.rate.text"),
    ("show", "entry.show.title", "entry.show.text"),
    ("settings", "entry.settings.title", "entry.settings.text"),
    ("changed", "entry.changed.title", "entry.changed.text"),
    ("fix", "entry.fix.title", "entry.fix.text"),
    ("fix-row", "entry.fix-row.title", "entry.fix-row.text"),
    ("fix-like", "entry.fix-like.title", "entry.fix-like.text"),
    ("fix-all", "entry.fix-all.title", "entry.fix-all.text"),
    // The corner relief (CamCraftLabs#1285). The one to a side (ways.rs `SIDE`) runs from **Fix this** and
    // **Fix chosen**, and for a script from `fix-finding`: SolidCraft v0.75.0 takes 32 entries, and the
    // other sides need one.
    (
        "fix-relieve-diagonal",
        "entry.fix-relieve-diagonal.title",
        "entry.fix-relieve-diagonal.text",
    ),
    // The other sides of a part that cannot be made from the top (CamCraftLabs#1642).
    (
        crate::other_sides::ENTRY,
        "button.other-sides",
        "entry.other-sides.text",
    ),
    ("show-all", "entry.show-all.title", "entry.show-all.text"),
    ("log-save", "entry.log-save.title", "entry.log-save.text"),
    // Export report, in the ribbon (CamCraftLabs#574).
    (
        "report-save",
        "button.report-save",
        "entry.report-save.text",
    ),
    // The tab Fix (CamCraftLabs#1386); its button Fix this calls `fix`.
    ("step-back", "entry.step-back.title", "entry.step-back.text"),
    ("step-next", "entry.step-next.title", "entry.step-next.text"),
    ("step-why", "entry.step-why.title", "entry.step-why.text"),
    (
        "step-other",
        "entry.step-other.title",
        "entry.step-other.text",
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
    // Edit intent, in the ribbon (CamCraftLabs#396).
    (
        crate::intent::EDIT_ENTRY,
        "button.intent-edit",
        "entry.intent-edit.text",
    ),
    // Confirm threads, in the ribbon (CamCraftLabs#616).
    (
        crate::tapped::ENTRY,
        "entry.tap-confirm.title",
        "entry.tap-confirm.text",
    ),
    // Show jaws, in the ribbon (CamCraftLabs#1085).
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
/// The buttons at the top of the panel (here and below, the entry and the text id of the label):
/// always there, above the answer (CamCraftLabs#1386).
pub const TOP_BUTTONS: [(&str, &str); 2] = [
    ("rate", "button.rate"),
    ("settings", "entry.settings.title"),
];
/// **Fix this**, the fix that the step names, and the button that picks another one.
pub const STEP_FIX: [(&str, &str); 2] = [
    (crate::steps::FIX, "button.step-fix"),
    (crate::steps::OTHER, "entry.step-other.title"),
];
/// The buttons under them.
pub const STEP_BUTTONS: [(&str, &str); 3] = [
    (crate::steps::BACK, "entry.step-back.title"),
    (crate::steps::NEXT, "entry.step-next.title"),
    (crate::steps::WHY, "entry.step-why.title"),
];
/// The buttons for the whole part, in the tab All: every corner, and every rule again. What a
/// shop asks for now and then is in the ribbon ([`WORKSPACES`]).
pub const PART_BUTTONS: [(&str, &str); 2] = [
    ("fix-all", "button.fix-all"),
    ("show-all", "entry.show-all.title"),
];
/// The button that tries the other sides, in a row of its own in the tab All (CamCraftLabs#1642).
pub const SIDE_BUTTONS: [(&str, &str); 1] = [(crate::other_sides::ENTRY, "button.other-sides")];
/// The plugin's workspace: the ribbon has the actions that are seldom used, and the panel stands
/// beside it. Its buttons are always on, so each one does something in every design. **Settings**
/// is in the panel too, because its texts send a beginner there.
pub const WORKSPACES: [Workspace; 1] = [Workspace {
    id: super::ID,
    name: super::NAME,
    // Not the Design workspace's icon (CamCraftLabs#1505): the plugin's own workspace, finding
    // what is wrong with a part, from SolidCraft's icon set.
    icon: "find_kinds",
    groups: &[
        (
            "ribbon.group.setup",
            &[
                "settings",
                // The design's machining intent (CamCraftLabs#396).
                crate::intent::EDIT_ENTRY,
                // The rating's tap drill proposals (CamCraftLabs#616).
                crate::tapped::ENTRY,
                // The vise jaws of the ways to hold round the part (CamCraftLabs#1085).
                crate::jaws::ENTRY,
            ],
        ),
        // The shop report (CamCraftLabs#574) and the run log.
        ("ribbon.group.save", &["report-save", "log-save"]),
    ],
    // It says "Press Check part first" in a panel that no check has drawn yet (CamCraftLabs#1498).
    on_enter: "changed",
    // It hides the panel there (component/changed.rs). An entry of its own would be the 33rd, and
    // SolidCraft v0.75.0 takes 32 (`craft-plugin`); `intent` only reads, as a hook must.
    on_exit: "intent",
}];
/// The entries of the hole and radius fixes (CamCraftLabs#312), one per
/// `machinability::holefix::Action` but the two corner reliefs: `fix-<action id>`, named as the
/// action's title. **Fix this** and **Fix chosen** call the one that the row has (ways.rs); nine
/// buttons of their own did not fit in the panel (CamCraftLabs#1498).
pub const HOLE_BUTTONS: [(&str, &str); 7] = [
    ("fix-through", "entry.fix-through.title"),
    ("fix-shorten", "entry.fix-shorten.title"),
    ("fix-smaller-drill", "entry.fix-smaller-drill.title"),
    ("fix-larger-drill", "entry.fix-larger-drill.title"),
    ("fix-grow-radius", "entry.fix-grow-radius.title"),
    ("fix-chamfer-edge", "entry.fix-chamfer-edge.title"),
    ("fix-widen-slot", "entry.fix-widen-slot.title"),
];
/// The buttons above the findings: they act on the row clicked last or its group. `fix-row` and
/// `fix-like` have their own words here, not their names in [`ENTRIES`]: the button stands above
/// the list whose chosen row it acts on (CamCraftLabs#309).
pub const FIX_BUTTONS: [(&str, &str); 2] = [
    ("fix-row", "button.fix-row"),
    ("fix-like", "button.fix-like"),
];
/// The button of the Make it tab.
pub const MAKE_BUTTONS: [(&str, &str); 1] = [(crate::make_it::ASK_ENTRY, "entry.make-it.title")];
/// The entries only the buttons of the panel and of the ribbon call, besides `show` (the click on a row).
pub const PANEL_ENTRIES: [&str; 12] = [
    "fix-row",
    "fix-like",
    "fix-all",
    "fix-relieve-diagonal",
    crate::other_sides::ENTRY,
    "show-all",
    "log-save",
    "report-save",
    crate::steps::BACK,
    crate::steps::NEXT,
    crate::steps::WHY,
    crate::steps::OTHER,
];
