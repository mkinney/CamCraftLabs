---
issue: 1505
summary: "The dialog behind Settings is titled Settings, with the fields in the order of the work; the workspace and ribbon buttons have icons of their own; one name for the check; the three leftover texts mended"
---

## CamCraftLabs#1505 - Settings, icons and the one name of the check

The points left from the window test of CamCraftLabs#1499 (SolidCraft 0.75.0): the Settings
dialog of both plugins, the workspace and ribbon icons, the two names of the check, and three
texts of the machinability plugin.

**Decided.**

- **Base.** Main, with CamCraftLabs#1499 and the window test of CamCraftLabs#1546 merged into this
  branch.
- **Settings dialog.** The mechanism is main's (CamCraftLabs#1546): the `settings` entry has the ribbon
  button and no dialog of its own; it opens the form of the check (`rate`, `check`) filled with the
  saved values, and that entry has no button, so SolidCraft never opens the form with the defaults.
  SolidCraft titles a form with the title of its entry's schema, so the schema of `rate` and `check`
  is titled "Settings" (`manifest::settings_form`), in every language.
- **The order of the fields.** The root of each schema gets `"x-solidcraft-field-order": "declared"`,
  and the fields stand in the order of the work, one section after another, each heading once. The
  serde_json `preserve_order` feature keeps that order in the manifest (a feature of the existing
  dependency, not a new crate; the workspace build unifies it into the other crates, whose tests
  pass with it).
- **The item hashes of the data texts.** `findings` names a list item without an `id` by the hash
  of its shown texts, read in the order of the keys. The serde_json `preserve_order` feature of the
  plugin crates unifies into every crate of a workspace build, and the catalogs' ids were made with
  the keys in their alphabetical order, so `texts_of` reads the keys in that order always: an
  item's hash is the same in every build, and the shipped component's translations keep their ids.
  The two `findings` tests that read the order of the keys read them as a set instead.
- **Icons.** The workspace wears a name of SolidCraft's own icon set, not the Design workspace's
  `ws_design`: Machinability `find_kinds`, Moldability `eye`. Every entry with a ribbon button of
  its own (the Inspect tab's and the workspace's) wears an icon drawn by us, `icons/<entry>.svg`, in
  SolidCraft's icon SVG subset and palette (its `lint_icons.py` rules, as the plugin guide's
  "Icons and pictures" lists them); `package.sh` ships the folder.
- **One name.** The check is **Check part** everywhere in the machinability plugin: the ribbon
  label, the panel button and the name of the entry `rate` in the documentation. Moldability keeps its own name, **Check moldability**.
- **Texts.** `list.not_checked` names the address of the Limits page
  (`https://github.com/mkinney/CamCraftLabs/blob/main/docs/machinability.md#limits`), and
  so do the notes of the machinability page and report and of the mold page (`docs/mold.md#limits-of-the-geometry`).
  Nothing stands directly behind an address, so that it can be copied. The help of **Show jaws** loses its
  raw backticks; `field.hardened` and `field.intent.hardened.help` lose "MACH-HARDEN" (the rule keeps its
  name in the rule docs, in the command line and in a requirement, where a user types it); the Log tab
  shows the saved log after a restart. All in every language.
- **The log after a restart.** The step into the workspace clears the panel, so it draws the
  newest rows of the saved log again (`component/changed.rs`). A press on a design without a part draws
  the whole log (`report::first_with_log`). The step has a fixed fuel of 1,000,000, and the whole log
  (50 lines of 300 bytes) took more than half of it in the CI. So each logged run keeps the newest 40
  rows ready, broken to the panel's width (`runlog::newest`); `…` stands last when the log has more, and
  the next check shows them all. A log of an older version shows after the next run. The
  `design.changed` listener, which shares that code, does not read the log and does not clear the tab.

**Why.** The window test of CamCraftLabs#1499 at SolidCraft 0.75.0 found them (points 16, 18,
19); the issue lists what each point costs the user: a dialog titled after another entry, fields
in the alphabetical order of their ids, a heading three times, two names of one action, a file
address the user does not have, raw backticks, and an empty Log tab after a restart.

**Dropped.**

- A marker in the form's values (the first form of this PR): a press in the ribbon opened a dialog
  with the defaults, and its **Apply** opened the filled one. The entry `settings` is read-only, and
  wrote the design's requirement, which SolidCraft refuses to such an entry. The mechanism of
  CamCraftLabs#1546 has neither problem.
- The `dialog@0.1` hook (prefill from saved data): it needs a new capability, the `dialog-provider` WIT
  export and a hook within its budget, and gives the same filled dialog.
- A separate `settings` schema that copies the fields: two schemas would drift, and the dialog behind
  **Settings** is exactly the check's dialog.
- `ws_design` for the workspace: it is the Design workspace's icon, and the plugin's workspace is
  its own (CamCraftLabs#1505).
- Keeping the item hash as it was (the order of the keys of the file under the feature): the
  catalogs would have to be re-made in every language, and the hash would change again with every
  build that turns the feature on or off.
- Renaming Moldability's check: its name, **Check moldability**, is already one everywhere.

**Cost to change.** SolidCraft's install review lists the entries by the title of their schema, so it
has two rows "Settings", `settings` and `rate` (or `check`), with different descriptions. A title of
the form apart from the entry's would need a field of SolidCraft. The field order lives in the schema's declaration and the `preserve_order` feature:
a crate that drops the feature would see the manifest's keys sorted again. The icons are plain
files in the package: replacing one changes only what is drawn, not the approval hash.
