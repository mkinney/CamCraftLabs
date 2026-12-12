## CamCraftLabs#461 - machinability plugin: a fix of several corners rounds what fits and names the rest

**Decided.**

1. **A fix of several corners rounds the ones that fit and leaves the others, and the panel says both.** The issue allows this or a refusal up front. The corners rounded are one `solid.fillet`, so one Undo takes the fix back. This replaces item 4 of [310-plugin-rating-shape.md](310-plugin-rating-shape.md) (all or none). When no chosen corner fits, the fix still changes nothing and says why.
2. **A wall's width is measured at the corner, along the corner edge.** Before, it was the extent of the whole face. SolidCraft merges walls in one plane, so the end wall of the demo part's T-slot is one face, 14 mm wide at the undercut and 6 mm wide at the corners. The old check let R3.9 pass there.
3. **A fix of several corners counts a sharp inside corner at the other end of the wall, chosen or not.** Both fillets need room there, so a half-rounded slot end, where the other corner has no room left, is not made. A corner chosen alone may use the whole wall, as before.
4. **The reply of `solid.fillet` is read for an error, and a failed fillet is deleted in the same run.** When SolidCraft cannot build a fillet, the command succeeds, with the feature and an `error` in its reply. SolidCraft refuses a run only at its end if a failing feature is left, and a refused run loses its panel updates (SolidCraft `docs/plugin-runtime.md`; 0.60.2 and 0.61.0 are the same here). That is why the issue's fix was silent. The plugin now deletes the failed feature, then tries the corners in halves, at most 40 tries, to find the ones SolidCraft refuses.
5. **`timeline.delete` joins the plugin's allowed commands (14).** It deletes only the fillet the same run made, by the id in that command's reply. It is also used when the check after the fillet fails, so that message is in the panel too. It is in no command group; the update asks the user to approve it.

**Why.** The owner's report: **Fix chosen** on the demo part's sharp-corner row changed nothing, and only SolidCraft's message log said why. Item 4 of decision 310 dropped probing because "the only way back inside a call is to fail it". SolidCraft's own test of the case (`a_failing_feature_is_in_the_reply_and_refuses_only_the_commit_that_keeps_it`) deletes the failed feature and commits the rest of the run.

**Dropped.**
- *Refusing the whole row up front*: the user would then fix the fitting corners one at a time.
- *A smaller radius for the narrow corners*: the radius comes from the tool; a smaller one asks for another tool, which is the user's choice. The message gives the largest radius that fits.
- *The same take-back for the hole and radius fixes*: they edit other features, so deleting one does not undo them; they still fail the call.

**Cost to change.** The rule is in `room.rs` (which corners fit) and `partial.rs` (the search and the messages). Going back to all or none is one condition in `component/apply.rs`. Without `timeline.delete`, a corner only SolidCraft can refuse would be silent again.
