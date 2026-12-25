---
issue: 1250
summary: "the Machinability fixes count, export, rate and change the part's body alone while the Show jaws are drawn, a click on a finding looks the body up in the list without the fixtures in both plugins, and the guide's two sentences about step jaws say what the code does"
---

## CamCraftLabs#1250 - the fixes and the row clicks count the Fixture bodies after Show jaws

**Decided.** The corner fix (`component/apply.rs`) and the hole, radius, chamfer and slot fixes (`component/apply_more.rs`) count the part's bodies with `machinability::jaws::parts`, as the rating and Moldability's fix already do, and their STEP export leaves the `Fixture:` bodies out: `file.export` with the part bodies when the design holds fixtures, `file.export_step` otherwise, before and after the fix. Both plugins look a finding's body up in `jaws::parts(&bodies()?)` (`component/clicks.rs`, Moldability's `component.rs`), because the row holds the index in the list without fixtures. The guide's Show jaws section says the step jaws are for a low part (the ways to hold offer them at most 4 x `min_grip` tall) and that they refuse a part narrower than twice the depth of the step (12.7 mm), which is what `jaws_fit` checks.

Each command of a fix that changes geometry names the part's body (`onbody.rs`): `targets` for the `solid.cylinder` of the hole fixes, `body` for `solid.fillet`, its `timeline.add` test and `solid.offset_face`. A `timeline.edit` or `timeline.redefine` names its feature and stays as it is. So a fix never changes a fixture.

**Why the body is named.** Once the fixtures no longer stop a fix, a command without a body reaches them: the review of PR #1272 measured that **Make it a through hole** cut 12.566 mm^3 out of a base plate, and out of a drawn jaw, while the panel reported the part only; and SolidCraft refused the corner fix when a fixture shared the corner's edge. The check after a fix reads the part alone, so it cannot see this.

**Why.** The issue's three points, read at 480ca423 and reproduced headless: with the jaws drawn, **Fix all sharp corners** refused with "the fix takes a design with one body; this one has 3", and a click on a finding in a design whose first body is the user's own `Fixture: base plate` failed with "no face of `Fixture: base plate` at the given index or point". Changing only the count would have rated the jaws: `apply::export` writes the whole design, so the fix would have checked and rated the fixture bodies too. Moldability's `component/design.rs` already solves the same problem the same way, so the fix follows it.

**Dropped.** Exporting the part to a second file and keeping `file.export_step` for the fixes: one export path with the fixture check is less to keep straight, and `file.export` with the part bodies was already granted and proven by Show jaws. Filtering the bodies after the export instead of excluding them: the STEP the fixes read would still hold the jaws, and the rating after a fix would count them. A native test for the click fix: the row-to-body lookup lives in the wasm component glue, and the two new sequence tests (`show-jaws-fix.json`, `user-fixture-first-click.json`) run the real plugin headless in CI and fail on the commit before the fix.

**Cost to change.** If a later release lets a plugin export a chosen file per run, the export could go back to one command; the count and the lookup would stay. A design with several part bodies would need the fixes to name which one to fix; today they refuse, as before.
