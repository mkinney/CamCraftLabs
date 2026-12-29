---
issue: 1546
summary: "Fourth window test, boxes 5 to 9: the Undo status, the reason of 9 to 13, the grey reason after the findings, the jaws in the view, and the cuts and NITs answered as SolidCraft limits"
---

## CamCraftLabs#1546 - The fourth window test's boxes 5 to 9, and the rest answered

PR #1550 mended the first four boxes of the fourth window test. This PR mends the rest that code
can mend, and answers the rest with the reason why SolidCraft does not allow it, as the issue's
"Done means" asks.

**Decided.**

- **After Undo of Make mold** (box 5): SolidCraft's undo clears the selection, so the status is the
  new `status.check_back` ("The check of the part is back: its steps stand as before, and nothing
  is selected."), and not the old "Blue on the part" line. **Make mold** puts it in the record
  (`stale.rs` `with_made`) and in the kept panel (`component/make.rs`), so that a click on a
  finding or a step after the Undo replaces it as any other status. The listener does not choose
  the line: it cannot tell an Undo from a click, since both come with the checked shape and a new
  token. Tested in `tests/stale.rs` and `tests/made.rs`. For the same reason one case is left: a click
  after the Undo, then Redo and Undo, brings back what the click said, with nothing selected.
- **"Places to fix: 9 -> 13" now says why** (box 6): when a fix raises a number of places, the line
  after the fix goes on with the new `step.fixed.more`: the fix changed the part, and the check counts
  places the part before it did not have. It stands after the places to fix and the places to consider,
  in both plugins, which had the same fault. `steps::follow`, tested in `tests/steps.rs` of both.
- **The tab All starts with the findings** (box 7): the whole reason of the grey **Fix all
  corners** stands in the list of the tab All after the findings and before the open requirements
  and the score, and not at the head of the list: the tab starts with what the check found, and at
  1280 the findings are in sight. The short reason stays above the list. This moves the place that
  CamCraftLabs#1498 chose; `overview::items`, tested in `tests/say.rs`.
- **A refused mold is said before the press** (box 8, its second case): PR #1550 already made the
  check plan the mold and say a refusal in a short line, with the whole reason on a click
  (`tests/window_four.rs`). Nothing further here.
- **Show jaws frames the view on the jaws** (NIT 3): after the draw, the run clears the selection
  and fits the view. SolidCraft 0.76.0's Fit frames the selection when there is one
  (`crates/ui-egui/src/lib.rs`, `frame_view_bounds`), and a rating or a step leaves its faces
  selected. A refused view command cannot take the jaws back, so the log says so. **Make mold** framed
  the selection in the same way and clears it too. `component/show_jaws.rs` and `component/make.rs`, held
  by `tests/jaws.rs` and `tests/must_fix.rs`.
- **The status after Show jaws stays** (NIT 3): the jaws are not the rated shape, so the listener, which
  runs after the press, wrote the rating's own status over the line that names the jaws: often "Blue on
  the part", with nothing selected. A press on the rated shape now notes its status in the rating's
  record (`rated::with_status`, `component/step.rs`), and the listener says that one; a click and a step
  after the jaws replace it. Tested in `tests/said_last.rs`. After an Undo of Show jaws the line stays
  until the next press: the listener cannot tell that Undo from a click.
- **The empty field Side of Show jaws** (NIT 3) says "Side (empty: as suggested)", as the field Jaws under
  it does with its first choice. SolidCraft's dialogs have no text in an empty field, so the title says it.
  `field.jaws.setup`, tested in `tests/jaws.rs`.

**Answered, with the reason why SolidCraft does not allow it.**

- **The reasons cut in the middle, "Fix step 6 at 1920" and "the machine reason at 1280"** (box
  8): both plugins break every panel text at the panel's width (28 columns of the 250 points
  SolidCraft gives the workspace panel), and `tests/narrow.rs` holds every cell of every state in
  every language to that width, so SolidCraft has no cell to cut across. The whole reason is
  always reachable: a click on a tab row opens it, **Why?** shows it, and a tab scrolls (CamCraftLabs#1503
  keeps a long refusal in its tab). What remains is the host's own squeezing: SolidCraft v0.75.0
  and v0.76.0 squeeze the last table of a panel to two rows when the one above is long, and at
  1280 x 720 give a workspace panel only its title bar; the plugin API asks a height once at
  docking and gives no way to keep the host from squeezing (`plugin-panel` `rows.rs`;
  CamCraftLabs#1498, #1515 answered the same squeeze as a SolidCraft limit, for the owner to
  accept).
- **NIT 1, the Moldability form**: SolidCraft draws a form from the entry's schema; the repeated
  headings, the scattered fields and the scrolling at 1280 are the host's. The title "Check
  moldability" on **Settings** is the check form's own title: `settings` opens that same form
  filled with the saved settings (CamCraftLabs#1550); its own Settings dialog is draft #1529.
- **NIT 2, the messages of a new design**: the three lines stand in three places by design
  (CamCraftLabs#1498: the top rows, the say lists and the step rows each say what to press on a
  design that is not rated); "No rows yet." is SolidCraft's own line for a list without one; and
  the empty rows between are the padding the listener writes so a new status replaces the old one
  without a clear (`set-data` cannot take a row away, and the listener is read-only within
  100 ms). CamCraftLabs#1550's box 4 changed this area; the next window test should re-check it.
- **NIT 4, the head after a fix**: the head counts the kinds of problems that still stand, not
  places, and after a fix the panel rates the design again and draws the head from the new rating.
  The fix of 8 places left its rule with places -- on the test part the fix raised the count,
  9 -> 13, which box 6 now says why -- so the head standing is right. CamCraftLabs#1550's box 4
  made the listener give the stored top back with the answer and the status; the next window test
  should re-check it.
- **NIT 5, "Blue on the part" in the tabs All and Mold**: the status is one line under the counts,
  the same for all tabs, and it does not change with the tab. After a step or a fix the faces are
  selected, so the line is true in each tab. Only the line after the Undo of **Make mold**
  was wrong, and it is mended above. The wording of the line is #1534's.
- **NIT 6, the cut panel title**: SolidCraft's header puts the plugin's name before the panel's
  title ("Plugin . Machinability . ...") and cuts what does not fit; the plugin cannot change the
  host's header (machinability `PANEL_TITLE`).
- **NIT 7, the 1280 workspace**: the size of a workspace panel is the host's: SolidCraft gives a
  plugin's workspace panel 250 points of width and, at 1280 x 720, sometimes only its title bar;
  the plugin asks a height once at docking and no later (CamCraftLabs#1498; #1515 point 4).

**Why.** The fourth window test (CamCraftLabs#1515's comment of 2026-12-28, listed in #1546) found
these; each answer names the code or the host behaviour it rests on. The grey reason after the
findings keeps #1498's promise -- the whole reason stands in the list, and the short one above --
while giving the findings the head of the tab, which is what the window test asked for.

**Dropped.**
- Changing `entry.check.title` so that **Settings** does not open a form titled "Check
  moldability": the form is the check's, and a second title would need a second form -- #1529's
  choice, not this PR's.
- Cutting the reasons to fewer rows for the 1280 squeeze: #1515 dropped the same cut -- the
  reason stands where it is in sight, and the whole text stays in the step and in **Why?**.
- Counting places instead of kinds in the head (NIT 4): the head and the tab Fix count the same
  steps, and the places of a step stand under it; two numbers for one thing would ask which is
  true when they differ.

**Cost to change.** `status.check_back` is one key in the catalogs and one line in `with_made`;
`step.fixed.more` is one key and one branch in each `follow`; the grey reason is one `extend`
whose place can move back; the `view.fit` of Show jaws is best effort and can be dropped. The
answers rest on SolidCraft 0.75.0/0.76.0 behaviour and change with it.
