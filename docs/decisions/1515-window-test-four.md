---
issue: 1515
summary: "The fourth window test ships as a fill-in owner-check doc; the answers of points 3 and 4 are restated on the issue for the owner; the PR references #1515 instead of closing it, and #1515 is complete only with passes and accepted answers, or the owner's waiver"
---

## CamCraftLabs#1515 - The fourth window test ships as an owner check; the answers of points 3 and 4 stand for the owner

**Decided.** The window test that #1515's "Done means" asks for ships as
`docs/plugins-window-test-four.md`: the steps, the expectation of each of the seven points on
`main`, and a fill-in table for both sizes, in the manner of
`docs/machinability-426-owner-check.md`. The answers to points 3 and 4 (SolidCraft's row
allocation; no workspace query or event in the plugin API) are restated on the issue with a tick
box for the owner to accept or drop each. The PR that carries the doc references #1515
(`Refs #1515`) and does not close it. The check is complete only when points 1, 2, 5, 6 and 7
pass at both sizes and the answers to points 3 and 4 are accepted, or the owner has waived what is
left, or moved it to a named issue, in a linked comment. A failed point, or an answer "ask for a
mend", keeps #1515 open.

**Why.** An agent job has no screen: starting the SolidCraft desktop app from one crashes it and
leaves the owner a crash dialog (the owner's rule of 2026-12-11), so the window test at both
sizes can only be run by the owner, and the issue's last comment asked for a new test version —
this is it. Points 3 and 4 are host behaviour: the row squeeze is the row allocation #1498 and
#1499 chose (`plugin-panel` `rows.rs`), and SolidCraft 0.75.0's plugin API gives no workspace
query and no workspace-opened event, so a mend in the plugin is not possible without lying.
The review of PR #1535 (finding 6) and the reopening of #1515 both say the issue stays open
until the owner has run the test or waived it, so the PR must not carry `Fixes #1515`.

**Dropped.**
- Mending points 3 and 4 in the plugin anyway: shortening the reason to two rows was already
  dropped in 1515-window-test-three.md (#1498 needs the reason in sight), and tracking the
  entered workspace would still say "here" after a restart, because a restart keeps the
  plugin's storage.
- Writing the owner's verdict into the doc or the issue: the agent is not the owner, so the
  verdict boxes stay unticked for the owner to fill.
- Calling the check complete when the table is filled and both verdicts are given: a "no" in the
  table and an answer "ask for a mend" fill it too, while the work is still open (the review of
  PR #1545).
- Closing #1515 from this PR: the "Done means" needs the owner's run with each point passed, and
  the owner's acceptance of the answers to points 3 and 4, or a waiver; a `Fixes #1515` would
  close it by keyword alone, which is how #1515 was closed and reopened once already.

**Cost to change.** The doc is fill-in and standalone: if the owner finds a fault, #1515 stays
open until it is mended and the point passes, or the owner waives it. If SolidCraft gains a
workspace event or binds a panel to its workspace, points 3 and 4 can be mended in the glue
without a change to the panel's layout (1515-window-test-three.md, "Cost to change").
