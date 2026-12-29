# The fourth window test (CamCraftLabs#1515): owner checks

The seven points of the third window test are answered on `main`: five are mended in code, each
with a test (PR #1535 and its two review fixes), and two are answered as SolidCraft limits
([decisions/1515-window-test-three.md](decisions/1515-window-test-three.md)). The issue's
"Done means" asks for one more thing: a window test with both plugins installed, at both sizes,
that no longer finds them. An agent job has no screen and may not start the SolidCraft desktop
app, so this file is that test, for the owner to run. Fill the tables in and commit the file.
A filled file is a record, not yet a pass: #1515 can be closed only when the conditions of
["When #1515 is complete"](#when-1515-is-complete) are met.

## Setup

- The SolidCraft version that `tools/solidcraft-cli/pin.env` names at the commit you test (0.76.0
  since CamCraftLabs#1552; the plugins do not install in an older one), with both plugins
  installed: the Machinability and Moldability release zips built from that commit of `main` (the
  CI run of the PR or commit under test).
- Run the whole test at **1920 x 1080**, then run it again at **1280 x 720**. Both columns below
  must be filled for every point.
- For points 1, 2, 5, 6 and 7, "yes" means: every step of the row was done at that size, and you
  saw what the row expects. A step that was not tried, or a point that is only partly gone, is a
  "no". For points 3 and 4, write what you saw; the verdict below decides them.
- Parts: any solid part with findings for points 2 and 3; for point 6 a cast part whose wall is
  under the limit (the check finds "Cast wall too thin", as the undercut part of
  `data/mold/solidcraft/undercut.step` does); an empty design for point 1.
- For point 7: set Settings to aluminium and gravity casting before the first check of a new
  design, and repeat once after a restart, since the point was seen with two designs after a
  restart.

## The seven points

| # | Point | Steps | Expected on `main` | 1920 x 1080 (yes / no, and what) | 1280 x 720 (yes / no, and what) |
|---|---|---|---|---|---|
| 1 | Make it on an empty design (Machinability) | Open an empty design, enter the Machinability workspace, press **Make it**, answer the three questions | No "The plugin did not run" box. The Machinability panel says the design has no body to rate and what to do instead ("Open a design with a solid body, then press Check part."), the way Check part on an empty design does. The panel keeps the reason. Held by the package test `make-it-empty-design` and `crates/machinability-plugin/tests/make_it.rs` | | |
| 2 | The deep narrow slot, tab Fix (Machinability) | Open a block with a deep narrow slot, **Check part**, open the slot's step in the tab Fix, then its **Why?** | The step's reason carries the Wireframe advice of the tab All too: "Hidden behind others? Set SolidCraft's Visual Style to Wireframe." (`status.selected.hint`, the second sentence of `status.selected` in every language). Held by `crates/machinability-plugin/tests/steps.rs` | | |
| 3 | 1280 x 720, tab Fix, a four-line reason | At 1280 x 720, with a reason of four lines, look at what is left of the step rows | **Answered, not mended**: the row squeeze is SolidCraft's row allocation (each table above the last gets at least four rows, the last is squeezed; `plugin-panel` `rows.rs`), the behaviour #1498 and #1499 chose. The plugin controls the text, not the rows. See the owner verdict below | | |
| 4 | Both panels after a restart | Press **Rate** and **Moldability** in Design, restart, open the workspace Moldability | **Answered, not mended**: the SolidCraft 0.75.0 plugin API (`wit/plugin.wit`) gives no way to ask which workspace is active and no event when another plugin's workspace opens, and the panel's visible state after a restart is the host's. See the owner verdict below | | |
| 5 | The view after Make mold (Moldability) | **Check part**, then **Make mold**, with an injection mold and with a casting mold | After the run the view frames the mold (the run ends with `view.fit`, best effort: a refused view command cannot unmake the mold, and the log says so). Not the grey corner of the block's inside. Held by `crates/moldability-plugin/tests/must_fix.rs` and `tests/unchecked.rs` (the glue is wasm-only) | | |
| 6 | Make mold with a "Must fix" open (Moldability) | Aluminium casting part with "Cast wall too thin": look at the head, the tab Mold and the **Make mold** button | The head ("Can't be made yet, 1 to fix") and the tab agree: the tab Mold lists the part's places that must be fixed ("The part has ...") beside what the mold needs, and the **Make mold** button is grey with its reason. The check reply carries `mold_ready` as the grey button shows it. Held by `crates/moldability-plugin/tests/must_fix.rs` | | |
| 7 | The lines before the first check (Moldability) | Settings: aluminium, gravity casting; new design (and once after a restart); look at the tab Fix before any check | The lines name the stored settings' material, way of making and pull direction ("Aluminium ...", gravity casting, the pull you chose), with the names the check and the Settings dialog use, not the fixed defaults. A free direction stands as its x,y,z. Held by `crates/moldability-plugin/tests/first.rs` | | |

## The owner's verdict on points 3 and 4

The answers stand in [decisions/1515-window-test-three.md](decisions/1515-window-test-three.md)
("Why" and "Dropped") and are restated on the issue. Tick one for each:

- Point 3 (the row squeeze at 1280 x 720):
  - [ ] Accept the answer: SolidCraft's row allocation, the behaviour #1498 and #1499 chose; the
        plugin controls the text, not the rows. Nothing further to mend.
  - [ ] Not accepted: ask for a mend (for example a shorter reason text, which
        1515-window-test-three.md dropped because #1498 needs the reason in sight). Say which.
- Point 4 (both panels after a restart):
  - [ ] Accept the answer: the host keeps the panel's visible state, and the plugin API has no
        workspace query or event. Nothing further to mend.
  - [ ] Not accepted: ask for a mend, or for a SolidCraft change (a workspace event or a panel
        bound to its workspace would let the glue mend it without a change to the panel's layout).

## After the run

- Commit this file with what you saw, also when a point fails.
- If a point is a "no" at either size, write what you saw in its column. The point stays open in
  #1515; a new issue for it does not by itself complete #1515.
- If an answer to point 3 or 4 is "Not accepted", the mend that you ask for is open work, and
  #1515 stays open.

## When #1515 is complete

The "Done means" of #1515 is met, and #1515 can be closed, only when each of these is true:

- Points 1, 2, 5, 6 and 7 each have a "yes" at both sizes, or the owner has waived the point.
- Points 3 and 4 each have both columns filled and the box "Accept the answer" ticked, or the
  owner has waived the point.

Otherwise #1515 stays open. After a mend, run that point again at both sizes and fill its row in
again; for point 3 or 4, give the verdict again too.

A waiver is the owner's own word that #1515 may close without that point, for example because the
work moves to another issue. List each one here with a link to the owner's comment that records
it; without the link it does not count.

| Point | Waived by the owner in (link) | Where the work goes on, if anywhere |
|---|---|---|
| | | |
