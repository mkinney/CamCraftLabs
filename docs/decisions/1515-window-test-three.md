---
issue: 1515
summary: "Third window test: empty Make it, the advice for hidden faces, the view after Make mold, Make mold with a Must fix, and the settings lines; points 3 and 4 answered as SolidCraft limits"
---

## CamCraftLabs#1515 - The third window test: five points mended, two answered

**Decided.** Five of the seven points of the third window test are mended in code, each with a
test; the other two are answered as SolidCraft limits, with the reason (below).

- **Make it on an empty design** (point 1): the run's rating fails before any change, so the
  failure goes the way a failed rating goes (`tell_panel` with the Make it entry): the panel says
  the problem and what to do, and the call ends without error, instead of SolidCraft's "The plugin
  did not run" box. The package test `make-it-empty-design` holds the reply. A cancel is no failed
  rating: it ends the call, and the rating that stands stays.
- **Hidden faces in the tab Fix** (point 2): **Why?** of a step whose faces are selected has the
  see-through advice of the tab All too, right under the place (`status.selected.hint`, the second
  sentence of `status.selected` in every language). The view can frame the faces of a deep narrow slot
  and still leave them hidden inside the block; both tabs now say how to see them.
- **The view after Make mold** (point 5): the run frames the view on the mold after its commands
  (`view.fit`, best effort: a refused view command cannot unmake the mold, and the log says so).
  The glue is wasm-only, so `tests/must_fix.rs` holds the source as `tests/unchecked.rs` holds
  the listener's.
- **Make mold with a "Must fix" open** (point 6): the part's own places that must be fixed stand
  beside what the button needs in `mold_tab::missing`, so the tab Mold lists them, the button is
  grey, and the say above the tab names them; the head ("Can't be made yet") and the tab no longer
  contradict each other. `Kept::complete` (moved out of the wasm glue) makes this testable, and
  the reply of `check` carries `mold_ready` as the grey button shows it
  (`check-undercut-machine`, `check-clean`, `check-casting`). A script can still make the mold of such a
  part: then the status says the must-fix after what was made, and the panel that stands after an Undo
  says what is missing (`tests/must_fix.rs`).
- **The lines before the first check** (point 7): they name the material, the way of making and
  the pull direction the stored settings hold, with the names that the check and the Settings dialog
  use; a free direction (typed, or from a picked face or edge) stands as its x,y,z. The defaults stand
  when no setting is stored (`tests/first.rs`).
- **One name is one lookup** (review of CamCraftLabs#1535): the `design.changed` listener draws these
  lines on its fixed fuel, and the first form of them read and translated the whole material table
  there and ran out of it. `build.rs` now makes a plain table of the names of the materials and
  processes in each language, from `data/mold` and the `mold` crate's translations, and
  `choices::row_name` searches it once. A test holds the table to what `mold::data` gives in every
  language. The paths of the panel's cells are written without `format!`, as those of the buttons are.
- **A failed check counts its rows once.** The listener empties the rows of another design's failed check
  under the first page, and counted them there each time: with the slowest saved settings in Russian that
  page took more than half its fuel. The record of the failed check now has the counts (`rows`); one of
  an older version has none, and is counted as before. The rows of every text are broken by their bytes
  (`plugin-panel` `width.rs` `words`), not by decoding each character of a text that is not ASCII.
- **The fuel check runs saved settings that are not the default**, for both plugins. In Moldability
  every material and every process of the dialog runs in every language, at half the listener's fuel,
  so the slowest one is found at each run and not written down once.

**Why.** The window test of CamCraftLabs#1499 found these; the issue lists what each shows. A
mold of a part that must be fixed bakes the problem in, so the button and the tab now say so as
the head does. The plugin API (SolidCraft 0.75.0 `wit/plugin.wit`) gives an entry no way to ask
which workspace is active and no event when another plugin's workspace opens, and the panel's
visible state after a restart is the host's; the row squeeze at 1280 x 720 is the host's
(`plugin-panel` `rows.rs`: each table above the last gets at least four rows, the last is squeezed
to two when the one above is long).

**Dropped.**
- The advice for hidden faces in the status, which is always in sight: it took four to five rows there and
  pushed the step out of sight at 1280 x 720 (review of CamCraftLabs#1535).
- Letting Make it fail the call and improving SolidCraft's box: the plugin cannot change that box,
  and #315 already chose the panel's reason for a failure before any change.
- A separate wording for the settings lines: the names of the materials and processes are there in
  every language; new parallel texts would need 16 more translations and could drift.
- The dialog's title of a material with its way of making, "(casting)": the next line names the way of
  making, and which materials go with which one is in the data files that the listener cannot read.
- Keeping the names beside the saved settings when a check saves them: settings that an older version
  saved have none, and a name would stay in the language of that check.
- Making Make mold refuse the run itself while a "Must fix" is open: the button is the panel's way
  in, and a script or an agent may still plan the mold; the grey button and the tab carry the
  reason, as every other button does (#1498).
- Shortening the reason above the list to two rows (point 3): the reason stands there because
  #1498 needs it in sight; cutting it would hide what the button does, and the whole text stays
  in the step and in **Why?**.
- Tracking the entered workspace to hide the panel on a ribbon press outside it (point 4): a
  restart keeps the plugin's storage, so the flag would still say "here" after a restart, and a
  ribbon press that shows the panel again is #1498's chosen behaviour.

**Cost to change.** The `mold_ready` reply key, the `rows` of a failed check's record and the two new texts
are additive; a later change can drop or reword them. If SolidCraft gains a workspace event or binds a panel to its workspace,
points 3 and 4 can be mended in the glue without a change to the panel's layout.
