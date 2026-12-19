---
issue: 461
summary: "machinability plugin: a fix of several corners rounds the ones that fit, as one fillet, and the panel names the rest (replaces \"all or none\", item 4 of CamCraftLabs#310); a wall's width is measured at the corner, not over the merged face; each fillet is tested with `timeline.add` and deleted before `solid.fillet` makes it, because a failed `solid.fillet` loses the whole run and its panel message; `timeline.add` and `timeline.delete` join the allowed commands for that only"
---

## CamCraftLabs#461 - machinability plugin: a fix of several corners rounds what fits and names the rest

**Decided.**

1. **A fix of several corners rounds the ones that fit and leaves the others, and the panel says both.** The issue allows this or a refusal up front. The corners rounded are one `solid.fillet`, so one Undo takes the fix back. This replaces item 4 of [310-plugin-rating-shape.md](310-plugin-rating-shape.md) (all or none). When no chosen corner fits, the fix still changes nothing and says why.
2. **A wall's width is measured at the corner, along the corner edge.** Before, it was the extent of the whole face. SolidCraft merges walls in one plane, so the end wall of the demo part's T-slot is one face, 14 mm wide at the undercut and 6 mm wide at the corners. The old check let R3.9 pass there. Only an edge parallel to the corner edge ends the wall: a sloped floor or top edge starts at the corner and was read as the end of a 20 mm wall after 0.8 mm. With no parallel edge across, the width is the extent of the face, as before, and the test in item 4 finds what does not fit.
3. **A fix of several corners counts a sharp inside corner at the other end of the wall, chosen or not.** Both fillets need room there, so a half-rounded slot end, where the other corner has no room left, is not made. A corner chosen alone may use the whole wall, as before.
4. **The fillet is tested with `timeline.add` before `solid.fillet` makes it.** When SolidCraft cannot build a fillet, the `solid.fillet` command fails, and "refused calls poison the transaction, even if guest code catches the error" (SolidCraft 0.60.2 `docs/plugin-runtime.md`). The run is then refused and its panel updates are lost, so the panel message that decision 310 wrote for this case never showed. `timeline.add` of the same fillet succeeds with the `error` in its reply, and the plugin may delete the feature and go on. The plugin tests all the corners that fit, deletes the test, and when it failed tests smaller groups, at most 40 tests, to find the corners SolidCraft refuses. When more corners were refused than kept, the last test is the refused ones without the kept ones: a corner beside a cross hole was built alone but spoiled every fillet it shared, so 1 corner was rounded instead of 7. `solid.fillet` then runs once, on corners that were built together in a test.
5. **`timeline.add` and `timeline.delete` join the plugin's allowed commands (15).** `timeline.add` only adds a test fillet. `timeline.delete` deletes only a fillet the same run made, by the id in that command's reply: each test, and the fix itself when the check after it fails, so that message is in the panel too. Neither is in a command group; the update asks the user to approve them.
6. **The check after a fix takes two sharp corners for the same one only within the radius** (`machinability::fix::compare`, so the CLI and the page too; before, twice the radius plus 0.5 mm). A corner across a 6 mm slot was taken for the one just rounded with R3, the radius the panel's message gives, and the fix was refused. Any other corner is at least the radius away, because the fillet takes that much of the wall.

**Why.** The owner's report: **Fix chosen** on the demo part's sharp-corner row changed nothing, and only SolidCraft's message log said why. Item 4 of decision 310 dropped probing because "the only way back inside a call is to fail it". SolidCraft's own test of the case (`a_failing_feature_is_in_the_reply_and_refuses_only_the_commit_that_keeps_it`) deletes the failed feature and commits the rest of the run.

**Dropped.**
- *Refusing the whole row up front*: the user would then fix the fitting corners one at a time.
- *A smaller radius for the narrow corners*: the radius comes from the tool; a smaller one asks for another tool, which is the user's choice. The message gives the largest radius that fits.
- *The same take-back for the hole and radius fixes*: they edit other features, so deleting one does not undo them; they still fail the call.

**Cost to change.** The rule is in `room.rs` (which corners fit) and `partial.rs` (the search and the messages). Going back to all or none is one condition in `component/apply.rs`. Without the test, a corner only SolidCraft can refuse would be silent again.
