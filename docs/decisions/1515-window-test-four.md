---
issue: 1515
summary: "The fourth window test is a fill-in check with the results of the 0.76.0 run in it; point 4 is a point to pass, points 2 and 3 have a verdict of the owner; CamCraftLabs#1515 is complete only with passes and accepted answers, or the owner's waiver"
---

## CamCraftLabs#1515 - The fourth window test ships as an owner check, complete only with passes and accepted answers

**Decided.** The window test that the "Done means" of CamCraftLabs#1515 asks for ships as
`docs/plugins-window-test-four.md`, in the manner of `docs/machinability-426-owner-check.md`: the
steps, the named part and the expectation of each point, and a table for both sizes.

- The table has the results of
  [the run of 2026-12-29](https://github.com/mkinney/CamCraftLabs/issues/1515#issuecomment-8169590942)
  (SolidCraft 0.76.0, plugins at `2ef819aa`). Asked for is only what that run left open: point 2,
  point 3, and the casting mold of point 5.
- Points 1, 2, 4, 5, 6 and 7 are points to pass, with a "yes" at both sizes.
- Point 3 (SolidCraft's row allocation) has a verdict of the owner in place of a "yes". Point 2 has one
  beside its "yes": the row asks whether the Wireframe advice stands in **Why?** and works, and the
  verdict is about the view before Wireframe, which the run still saw inside the block.
- The check is complete only when each point to pass has passed at both sizes and both verdicts are
  "Accept the answer", or the owner has waived what is left, or moved it to a named issue, in a linked
  comment. A "no", an empty cell, or an answer "ask for a mend" keeps CamCraftLabs#1515 open.
- The PR references the issue (`Refs`) and does not close it.

**Why.** The run no longer finds point 4 in SolidCraft 0.76.0, which is now the plugins' least version
(CamCraftLabs#1552). Its answer ("the host keeps the panel's visible state") was about 0.75.0, so to
accept it or to ask for a mend would both be untrue. The same picture of point 2 was a "yes" by the
row and "partly" by the run; now each of its two halves has one place. The row squeeze of point 3 is
the one that CamCraftLabs#1498 and CamCraftLabs#1499 chose to live with (`plugin-panel` `rows.rs`), and
the run still finds it. The parts are named because the result depends on them: the undercut part gives
"2 to fix" as a permanent-mold casting, and without an injection machine **Make mold** is grey.

**Dropped.**
- Saying that only the owner can run the test: a job did, on a hidden screen. A job without one still
  may not start the desktop app, and no job gives the owner's verdicts.
- Asking for the whole test again: the run did it at both sizes. A new result of a row replaces it.
- Writing the owner's verdict into the doc or the issue: the agent is not the owner, so the boxes stay
  unticked.
- Deciding that the Wireframe advice alone settles point 2: the run calls the point "still there,
  partly", so that is for the owner to accept.
- Calling the check complete when the table is filled and the verdicts are given: a "no" and an answer
  "ask for a mend" fill it too, while the work is still open (the reviews of PR #1545).
- Closing CamCraftLabs#1515 from this PR: a keyword closed it once already, before the test was run.

**Cost to change.** The doc is fill-in and stands alone. If a later SolidCraft brings point 4 back, its
row gets a "no" and the issue stays open. If SolidCraft gives a panel more rows, point 3 can become a
point to pass, as point 4 did.
