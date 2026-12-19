---
issue: 309
summary: "The plugin panel's screenshots on the slot plate and the demo part (headless SolidCraft 0.61.0 on a Linux test host); long rows of the findings list go on in the next row; a panel's buttons cannot be hidden, so the hole and radius buttons always show (open for the owner)"
---

## CamCraftLabs#309 - the panel screenshots, what they showed, and what is left

**Decided.**

1. Four screenshots, taken 2026-12-11 in SolidCraft 0.61.0, are under `docs/panel/`: the panel of
   the slot plate of CamCraftLabs#263 and the panel of the demo part of CamCraftLabs#267, each as
   a crop of the docked panel and as the whole window. They were taken headless on a Linux test
   host, under Xvfb, through SolidCraft's control channel. The plugin was built from the plugin
   code of commit `10e82b5f`, installed with `plugin.install` and the same approvals the Install
   screen gives (the `file` command group, the `work-folder-for-step-export` folder, 512 MiB).
   The parts are the repository's own `tools/solidcraft-parts/designs/slot_plate.sc` and
   `machinability_demo.sc`. The panel was resized to 900 pt with `panel.resize`, because a fresh
   Linux install opens it at about 300 pt and clips it. The host was then put back to the
   released plugin 0.2.0 with its original grant, and the scratch folder was deleted.
2. The screenshots showed that the plugin itself cut long rows of the findings list to one row of
   44 characters ending in "...", so that four of the demo part's six rule rows lost their points.
   A long rule, problem or place now goes on in the next row of the list, with the same row id, so
   a click on either row is a click on the same thing (`src/list.rs` `rows`;
   `tests/panel_whole_rows.rs`).
3. The PR says `Refs #309`, not `Fixes`. Two things are open:
   - **New screenshots.** The four here are from before item 2 (and before the **Edit intent**
     button of CamCraftLabs#396), so they still show the "..." rows.
   - **The hole and radius buttons that do not apply** (next section): the owner decides whether
     the limit is acceptable for closing the issue.

**Host limit: a panel's buttons cannot be hidden or greyed.** The issue asks that the fix section
list only the fixes that apply, with no buttons for a rule without an automatic fix. In SolidCraft
0.60.2 and 0.61.0 (both read at their tags):

- a panel's layout is fixed: `ui-provider.describe` must return the layout of `plugin.json`
  (`docs/plugins.md`, "Docked panels"), and a run can change only the panel's data;
- a toolbar draws every button it declares, always enabled (`ui-egui`
  `panel_runtime/plugin.rs`, `button`);
- the `controls` widget of UI version 2 has a button whose `enabled` can follow the data, but a
  plugin with a `describe` cannot return that widget yet (`docs/plugins.md`, "Panels from the UI
  kit's own controls (preview)").

So **Make it a through hole**, **Shorten the hole**, **Smaller common drill**, **Larger common
drill** and **Grow the radius to the tool** always show. What the plugin does instead: the fix area
under the buttons says what applies to the chosen row, and a button on a row of another rule
changes nothing and says why. A table's rows do follow the data, so the fixes that apply could be
clickable rows in place of buttons; that is a new layout and was not done here.

**Why.** The Done means of #309 ask for panel screenshots on those two parts. The app could not be
started from the job's shell on the Mac, so the headless Linux host that #319 and #384 used was
used again.

**Dropped.** A rendered mock of the panel: it is not a screenshot of the real one. A wider row
limit in place of more rows: the panel's opening width shows about 44 characters, and SolidCraft
cuts the rest. Shorter rule titles: they are the page's titles (CamCraftLabs#282). Leaving the
development build on the test host.

**Cost to change.** New screenshots replace the four PNGs under `docs/panel/`, the note in
`docs/machinability-plugin.md` and item 3 here. To take them: build the zip with
`crates/machinability-plugin/package.sh`, install it with `plugin.install` (its dry-run hashes and
the Install approvals), `doc.open` the part in a new tab, `plugin.run` the `rate` entry with no
settings, `panel.resize` to 900 pt, `ui.screenshot`. The crop box is the docked panel of a
2560x1600 window at scale 1 (x 1650-2552); the slot-plate crop is trimmed to its content
(y 160-940).
