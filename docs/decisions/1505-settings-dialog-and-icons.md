---
issue: 1505
summary: "Settings opens its own dialog titled Settings with the fields in the order of the work; the workspace and ribbon buttons have icons of their own; one name for the check; the three leftover texts mended"
---

## CamCraftLabs#1505 - Settings, icons and the one name of the check

The points left from the window test of CamCraftLabs#1499 (SolidCraft 0.75.0): the Settings
dialog of both plugins, the workspace and ribbon icons, the two names of the check, and three
texts of the machinability plugin.

**Decided.**

- **Base.** Main: CamCraftLabs#1499 (the workspace, the Settings entry and the panel buttons this
  PR mends) merged while this PR was prepared, so the PR sits on main alone.
- **Settings dialog.** The `settings` entry of each plugin takes the rating/check schema itself
  (Machinability: `options::rate_schema()`, Moldability: `options::check_schema()`), so its dialog
  carries the entry's own title, "Settings", and the fields of the work. The root of each schema
  gets `"x-solidcraft-field-order": "declared"`, and the fields stand in the order of the work,
  one section after another, each heading once. The serde_json `preserve_order` feature keeps that
  order in the manifest (a feature of the existing dependency, not a new crate; the workspace
  build unifies it into the other crates, whose tests pass with it).
- **The item hashes of the data texts.** `findings` names a list item without an `id` by the hash
  of its shown texts, read in the order of the keys. The serde_json `preserve_order` feature of the
  plugin crates unifies into every crate of a workspace build, and the catalogs' ids were made with
  the keys in their alphabetical order, so `texts_of` reads the keys in that order always: an
  item's hash is the same in every build, and the shipped component's translations keep their ids.
  The two `findings` tests that read the order of the keys read them as a set instead.
- **The marker.** SolidCraft's ribbon and menu presses open the entry's own dialog with the
  schema's defaults and no prefill from the plugin's storage (`docs/plugins.md`, "Menu and ribbon
  entries"); the plugin's WIT world has no `dialog-provider` export, so the `dialog@0.1` hook of
  "Start a settings dialog from saved data" is not available to it. The plugin therefore marks the
  values it opens a dialog with (`options::REOPEN`, an extra property the schema allows and the
  host keeps through Apply): a press in the ribbon or the Plugins menu comes without the marker,
  and the plugin opens the filled dialog instead of keeping the defaults; Apply in the filled
  dialog carries the marker, and the run keeps its fields as the user's settings.
- **Icons.** The workspace wears a name of SolidCraft's own icon set, not the Design workspace's
  `ws_design`: Machinability `find_kinds`, Moldability `eye`. Every entry with a ribbon button of
  its own (the Model tab's and the workspace's) wears an icon drawn by us, `icons/<entry>.svg`, in
  SolidCraft's icon SVG subset and palette (its `lint_icons.py` rules, as the plugin guide's
  "Icons and pictures" lists them); `package.sh` ships the folder.
- **One name.** The check is **Check part** everywhere in the machinability plugin: the entry's
  title, the ribbon label and the panel button (the texts that say "press Check part" already
  wore that name). Moldability keeps its own name, **Check moldability**.
- **Texts.** `list.not_checked` names the address of the Limits page
  (`https://github.com/mkinney/CamCraftLabs/blob/main/docs/machinability.md#limits`); the help of
  **Show jaws** loses its raw backticks; `field.hardened` loses "MACH-HARDEN" (the rule keeps its
  name in the rule docs and the design's intent help); the Log tab shows the saved log after a
  restart (`report::first_with_log`). All in every language of the plugin.

**Why.** The window test of CamCraftLabs#1499 at SolidCraft 0.75.0 found them (points 16, 18,
19); the issue lists what each point costs the user: a dialog titled after another entry, fields
in the alphabetical order of their ids, a heading three times, two names of one action, a file
address the user does not have, raw backticks, and an empty Log tab after a restart.

**Dropped.**

- The `dialog@0.1` hook (prefill from saved data without the transient defaults dialog): it needs
  a new capability, the `dialog-provider` WIT export and a hook within its budget; the marker
  gives the same filled dialog with none of them. The cost stands: a ribbon or menu press opens
  the host's defaults dialog first, and its Run reopens the filled dialog; the defaults are not
  saved. A later PR can move both entries to the hook.
- A separate `settings` schema that copies the fields: two schemas would drift, and the entry's
  dialog is exactly the rating's dialog.
- `ws_design` for the workspace: it is the Design workspace's icon, and the plugin's workspace is
  its own (CamCraftLabs#1505).
- Keeping the item hash as it was (the order of the keys of the file under the feature): the
  catalogs would have to be re-made in every language, and the hash would change again with every
  build that turns the feature on or off.
- Renaming Moldability's check: its name, **Check moldability**, is already one everywhere.

**Cost to change.** The marker is an extra schema property: dropping it means adopting the
`dialog@0.1` hook (capability, WIT export, hook budget) or accepting the defaults dialog as the
only dialog. The field order lives in the schema's declaration and the `preserve_order` feature:
a crate that drops the feature would see the manifest's keys sorted again. The icons are plain
files in the package: replacing one changes only what is drawn, not the approval hash.
