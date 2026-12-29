---
issue: 1515
summary: "The second window test run leaves rows 2 and 7 a no at both sizes: the Wireframe line stands in the tab Fix step under the place in both views, and a design without a check of its own shows the first page whether the workspace was entered or the design only changed; the view before Wireframe and the row squeeze stay the owner's verdicts"
---

## CamCraftLabs#1515 - The second run's rows 2 and 7: two mends, the verdicts stay the owner's

**Decided.** Two mends, each with a test:

- **Row 2, the Wireframe line** (`status.selected.hint`): it stands in every tab Fix step that has
  faces, right under "Where:", with **Why?** shut as well as open (`machinability-plugin`
  `steps::lines`). No new text: the key is already in every catalog. The status stays short. The
  test is `the_step_says_how_to_see_hidden_faces`, red without the change.
- **Row 7, a design without a check of its own** (`moldability-plugin` `component/changed.rs`): the
  `design.changed` listener draws the first page — the settings the check will take — when the one
  kept record is of another design or there is none, whether the workspace was entered or a new
  design opened while it stays open, and replies `checked: false` as it does for a design no check
  has seen. The decision is `stale::unchecked`; the tests are
  `a_design_without_its_own_check_gets_the_first_page` and the sequence
  `design-without-its-own-check`.

**Why.** The second window test run (2026-12-29, SolidCraft 0.76.0, plugins at `41539d9a`) found
row 2 "no" at both sizes — the advice stood only in **Why?**, about five scroll steps down, while
the panel said "Blue on the part: the place of this step" — and row 7 "no" at both sizes — a new
design opened while the workspace stays open showed "This panel is not of this design: press Check
part." and no "It checks:" lines, while leaving and re-entering the workspace showed them.
Machinability's listener already draws its first page for a design without a rating whether entered
or not; Moldability now does the same for its one kept record.

**Dropped.**
- The line in the status, always in sight: dropped at the review of CamCraftLabs#1535, where its rows
  pushed the step out of sight at 1280 x 720; the status stays short.
- The line only on the steps known to hide their faces (deep and narrow): the plugin cannot know
  whether the current view hides a face, and the conditional wording reads right on any step; the
  gate is the same "has faces" gate the status and the tab All use.
- Changing row 2's expectation to the slot's floor, or selecting the walls too: the run leaves
  whether the row's words or the plugin should change open for the owner; the finding names only the
  floor, and the step marks what the finding names.
- Keeping "This panel is not of this design" for a record of another design: that line said the
  panel was stale, but the open design had no check of its own, so the first page is what entering
  the workspace already showed. CamCraftLabs#1546's way back is unchanged: the record of the checked
  design is still its own when the user returns to it, and its answer stands again.
- Changing Machinability: its listener already draws the first page for a design without a rating.

**Cost to change.** The row 2 line is one key reused from the status; a later move of it edits
`steps::lines` and its test together. The row 7 decision is one function (`stale::unchecked`) used
by the listener; a later change of the reply or the page edits that function and `changed::changed`
with the two tests above. If the owner's verdict 2 or 3 asks for a different place, the same files
change.
