---
issue: 1515
summary: "The second window test run leaves rows 2 and 7 a no at both sizes: the Wireframe line stands in the tab Fix step under the place in both views, and a design opened beside a checked one shows in the tab Fix the settings the check will take, with the rest of the panel grey as before; the view before Wireframe and the row squeeze stay the owner's verdicts"
---

## CamCraftLabs#1515 - The second run's rows 2 and 7: two mends, the verdicts stay the owner's

**Decided.** Two mends, each with a test:

- **Row 2, the Wireframe line** (`status.selected.hint`): it stands in every tab Fix step that has
  faces, right under "Where:", with **Why?** shut as well as open (`machinability-plugin`
  `steps::lines`). No new text: the key is already in every catalog. The status stays short. The
  test is `the_step_says_how_to_see_hidden_faces`, red without the change.
- **Row 7, a design without a check of its own** (`moldability-plugin` `component/changed.rs`): the
  `design.changed` listener replies `checked: false` when the one kept record is of another design, as
  it does for a design no check has seen. When the user steps into the workspace the panel is cleared
  and gets the whole first page, as before. When the workspace stays open, the panel of the check goes
  grey as before (buttons off, "This panel is not of this design" in the status and the tab Mold), and
  only the tab Fix is new: it has the settings that the check will take ("It checks: ..."). The
  decision is `stale::heard` (`stale/other.rs`); the tests are `tests/other_design.rs`, which looks at
  every table and button there and back in every language, and the sequence
  `design-without-its-own-check`. `ci/listener_check.py` measures the fuel of both directions.

**Why.** The second window test run (2026-12-29, SolidCraft 0.76.0, plugins at `41539d9a`) found
row 2 "no" at both sizes — the advice stood only in **Why?**, about five scroll steps down, while
the panel said "Blue on the part: the place of this step" — and row 7 "no" at both sizes — a new
design opened while the workspace stays open showed "This panel is not of this design: press Check
part." and no "It checks:" lines, while leaving and re-entering the workspace showed them.
The listener can write rows and not clear them, so whatever it writes over a checked panel must have a
way back.

**Dropped.**
- The line in the status, always in sight: dropped at the review of CamCraftLabs#1535, where its rows
  pushed the step out of sight at 1280 x 720; the status stays short.
- The line only on the steps known to hide their faces (deep and narrow): the plugin cannot know
  whether the current view hides a face, and the conditional wording reads right on any step; the
  gate is the same "has faces" gate the status and the tab All use.
- Changing row 2's expectation to the slot's floor, or selecting the walls too: the run leaves
  whether the row's words or the plugin should change open for the owner; the finding names only the
  floor, and the step marks what the finding names.
- The whole first page over the panel of a check (the first form of this mend, dropped at the review of
  PR #1564): the buttons of the check stayed on, rows of its step stayed under the settings, and the
  tabs All and Pour did not come back with the checked design. The listener keeps no copy of those two
  tabs, so it leaves their rows, and the status that says whose they are stays too.
- Giving All and Pour back after a step into the workspace on another design, which clears them: `main`
  has that too. It needs the rows of both tabs in the record that the listener reads on its small fuel.
- Changing Machinability: its listener draws the first page only when no rating is kept or the user steps
  into the workspace; beside the rating of another design it keeps that panel.

**Cost to change.** The row 2 line is one key reused from the status; a later move of it edits
`steps::lines` and its test together. The row 7 decision is one function (`stale::heard`) used
by the listener; a later change of the reply or the page edits that function and its tests. If the
owner's verdict 2 or 3 asks for a different place, the same files change.
