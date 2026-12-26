# machinability plugin for SolidCraft

A SolidCraft plugin that rates the open design the way the [machinability tool](machinability.md) does. It gives the same score, verdict, setups, deductions and findings as the CLI, the MCP server and the web page (CamCraftLabs#220). It runs inside SolidCraft, with no AI and no network. Its design decisions are in [decisions/220-machinability-plugin.md](decisions/220-machinability-plugin.md).

## Install

You need SolidCraft 0.60.2 or newer (desktop). The plugin's own README has the same steps for users, one action per step through SolidCraft's screens, with short **Use it**, **Update / remove** and **Troubleshooting** sections ([release/solidcraft-machinability/repo/README.md](../release/solidcraft-machinability/repo/README.md), published as the README of `mkinney/solidcraft-machinability`; CamCraftLabs#319). The web page links it.

1. Get the release zip `machinability-<version>.zip`. Releases come from `mkinney/solidcraft-machinability` ([machinability-plugin-release.md](machinability-plugin-release.md), CamCraftLabs#222). Until the first release is published, the zip is the `machinability-plugin` artifact of the `machinability-plugin` CI workflow. You can also build it yourself (see **Build** below).
2. In SolidCraft, open **Preferences > Plugins**, choose **Install plugin…** and pick the zip. **Install from URL…** sits beside it on the same page, and the release repository's README gives it after the zip steps, as the way to install straight from GitHub: paste `mkinney/solidcraft-machinability` (add `@v0.2.2` to pin a version) and choose **Review package**; the confirmation screen is the same one. Every SolidCraft build this plugin supports offers the form (0.52.0 and later); the Mac App Store build is the one exception: it installs from a `.zip` the user picks only, because App Review guideline 2.5.2 bars downloading code that adds features (SolidCraft `crates/ui-egui/src/plugin_install.rs`, `from_addresses()`, issue #26091).
3. The confirmation screen shows the summary ("Rates how easy the open design is to mill on a 3-axis mill: a score, the setups and each finding on its faces. Fix rounds sharp corners and fixes holes and small radii, as normal undoable edits. Runs on your computer; no network access.") and lists what the plugin asks for:
   - **Files: the `file` command group** ("Read or write files within the approved folders"). The plugin uses it for two commands: it exports the open design to STEP, and, when it draws the vise jaws, exports only the part bodies, so the drawn jaws never reach the rating.
   - **A folder `work-folder-for-step-export`, read and write.** This is the plugin's work folder: it exports the open design to a STEP file here and rates it. Use **Browse…** to pick any empty folder of your own, for example `Documents/SolidCraft/machinability-work` in your home folder (SolidCraft cannot suggest one: **Install** stays off until a folder is chosen). Each rating writes `machinability-plugin.step` there, replacing the last one; a fix also writes `machinability-fixed.step` (the design after the fix, for the check). Each rated design also keeps its panel there, in `machinability-panel-<hash>.json`, where `<hash>` is 16 hex digits made from SolidCraft's id of the design (the list and what is open in it, so a click draws the panel again without rating again). The plugin keeps the ratings of the last 8 designs; when it drops an older one, it empties that design's panel file (a plugin cannot delete a file in SolidCraft 0.60.2), so you may see empty panel files there, and **Save the log to a file** writes `machinability-log.txt`. The plugin writes and reads no other file. Builds made before CamCraftLabs#307 called the folder `work`. SolidCraft keeps an approved folder only under the same name, so installing a newer build over one of those asks for the folder again.
   - **Use of 22 SolidCraft commands** (the list is below).
   - **Data in the design** (`storage@0.1`). The plugin keeps one small document of its own in each design you give a pass/fail requirement, a machining intent or a confirmed thread: the requirement line, the intent and the confirmed threads (see **Pass/fail requirement**, **Machining intent** and **Tapped holes**). SolidCraft saves it inside the `.sc` file and keeps it byte for byte when the plugin is not installed.
   - **Clock.** The plugin reads the time for its run log (the panel's **Log** tab).
   - **Entries and placement:** the entries by their ids. `rate`, `fix`, `fix-finding` and `intent-edit` read **Ribbon: Inspect**; the others read **Available by command**. The words "(unrecognized tabs appear under Plugins)" after the ribbon line are SolidCraft's, shown for every ribbon line: Inspect is a tab SolidCraft knows.
   - **Memory 512 MiB.** This is more than SolidCraft's default of 128 MiB, so the screen says how much the plugin asks for and what the default is. A rating needs more memory as the part gets more faces; CI measures the largest test parts at under half of this (see **Limits**). **Install** approves it for this exact package; an update asks again. Fuel stays at SolidCraft's default ceiling, 100,000,000,000.
4. Choose **Install**.

The plugin calls only these twenty-two SolidCraft commands. Only the Apply fix entries and **Show jaws** change the design's shape: each fix with one of the five commands marked "Fix", as one undo step, and **Show jaws** by drawing its `Fixture:` bodies, also as one undo step (CamCraftLabs#1085); `timeline.add` only tests a fillet and `timeline.delete` only takes back a fillet or a corner relief that the same run made; `storage.set` changes only the plugin's own data in the design, when you give a new pass/fail requirement or machining intent. None of the twenty-two is in a command group except the two `file` commands, so `file` stays the only group the plugin asks for:

| Command | Why |
|---|---|
| `file.export_step` | Exports the open design to the work folder as STEP, the file it rates |
| `file.export` | Show jaws, and the fixes while its jaws are drawn: exports only the part bodies to the work folder, so a rating and a fix never see the drawn jaws (CamCraftLabs#1085, #1250) |
| `solid.box` | Show jaws: makes each jaw's blank box, before its cuts shape the jaw (CamCraftLabs#1085) |
| `solid.combine` | Show jaws: trims the V jaws' blanks against a wedge, to leave the V groove (CamCraftLabs#1085) |
| `solid.move` | Show jaws: turns each jaw blank and moves it into place round the part (CamCraftLabs#1085) |
| `solid.remove` | Show jaws: takes the last drawn jaws away before drawing new ones (CamCraftLabs#1085) |
| `appearance.assign` | Show jaws: colours the drawn jaws steel grey and half transparent, so the part stays visible (CamCraftLabs#1085) |
| `inspect.measure` | Reads the body names, to name the faces of a finding, and each body's volume, area and size, to tell whether the rating is still the design's (CamCraftLabs#310) |
| `model.faces` | Reads SolidCraft's face names, to match them to the STEP faces |
| `select.set` | Selects the faces of the finding you click |
| `solid.fillet` | Fix: rounds sharp inside corners |
| `view.fit` | Frames the selected faces after a click on a row, keeping the view direction |
| `solid.cylinder` | Fix: cuts a hole's floor away (through hole) or fills its bottom (shorter hole), and cuts a corner relief (CamCraftLabs#1285); Show jaws: cuts the relief grooves at the corners of the V jaws' groove (CamCraftLabs#1085) |
| `solid.offset_face` | Fix: moves a hole's wall to the nearest common drill size, or a deep narrow slot's walls back to a common cutter width |
| `inspect.face_kernel_info` | Reads which feature made a small radius or a round outside edge, to change it there |
| `timeline.inspect` | Reads that feature's type and fields: only a Fillet feature is changed |
| `timeline.edit` | Fix: sets the Fillet feature's radius to the tool radius |
| `timeline.add` | Tests a corner fix's fillet before it is made, to find the corners SolidCraft cannot round; each test is deleted again (CamCraftLabs#461) |
| `timeline.delete` | Takes back what the same run made: each test fillet, and the fillet or the corner reliefs of a fix when the check after it fails; it deletes nothing else (CamCraftLabs#461, #1285) |
| `timeline.redefine` | Fix: makes the Fillet feature of a round outside edge a Chamfer feature of the same edges (CamCraftLabs#573) |
| `storage.get` | Reads the pass/fail requirement, the machining intent and the confirmed threads kept in the design (CamCraftLabs#398, #395, #396, #616) |
| `storage.set` | Keeps a new pass/fail requirement, machining intent or confirmed thread in the design, only when it differs (one undo step) |

The entries, by id, with the name SolidCraft shows on their menu rows and dialogs (the ribbon buttons have the short labels **Rate**, **Fix corners**, **Fix finding** and **Intent**):

| Entry | Name | What it does |
|---|---|---|
| `rate` | Rate this design | Rates the open design and shows the panel (Inspect tab, Plugins menu) |
| `fix` | Fix sharp corners | Asks which sharp inside corners to round or to relieve, then does it: every one, one finding, or all like one (Inspect tab, Plugins menu) |
| `show` | Show a finding | Panel only: selects and frames the faces of the clicked row; a rule row shows only its findings, a group row opens its places |
| `show-all` | Show all | Panel only: lists every rule's findings again |
| `log-save` | Save the log to a file | Panel only: writes the last runs to `machinability-log.txt` in the work folder |
| `report-save` | Export a shop report | Panel only: rates the design again and writes a short Markdown report to `machinability-report.md` in the work folder (the **Export report** button; CamCraftLabs#574) |
| `settings` | Settings | Panel only: opens the rating settings |
| `fix-row` | Fix the chosen row | Panel only: rounds the corners of the chosen row: one place, a group, or the whole rule (the **Fix chosen** button) |
| `fix-like` | Fix all like this | Panel only: rounds every corner like the chosen row (the **Fix all like chosen** button) |
| `fix-all` | Fix all sharp corners | Panel only: rounds every sharp inside corner |
| `fix-relieve-diagonal` | Relieve the corners | Panel only: relieves the corners of the chosen row with a round cut through the corner point, on the diagonal, so that a square part fits (see **Apply fix: corner relief**) |
| `fix-relieve-side` | Relieve to one side | Panel only: relieves the corners of the chosen row into the shorter wall; the other wall stays whole |
| `fix-finding` | Fix a hole or a small radius | Fixes one hole, small-radius, round-edge, deep-slot or sharp-corner finding: an action and the finding's number or a point near it (Inspect tab as **Fix finding**, Plugins menu, a tool for agents) |
| `fix-through` | Make it a through hole | Panel only: cuts the chosen hole's floor away when it is within 3 mm of the other side |
| `fix-shorten` | Shorten the hole | Panel only: makes the chosen deep hole as deep as the rule's limit |
| `fix-smaller-drill` | Smaller common drill | Panel only: makes the chosen hole the next smaller common drill size |
| `fix-larger-drill` | Larger common drill | Panel only: makes the chosen hole the next larger common drill size |
| `fix-grow-radius` | Grow the radius to the tool | Panel only: grows the chosen small radius to the tool radius in its Fillet feature |
| `fix-chamfer-edge` | Chamfer instead of the round | Panel only: makes the chosen round outside edge a 45 degree chamfer of the same width, in its Fillet feature |
| `fix-widen-slot` | Widen to a common cutter | Panel only: widens the chosen deep narrow slot to the smallest common end mill that reaches its depth |
| `changed` | Is the machinability rating current? | Runs by itself after a design change and marks the rating out of date (a listener: no ribbon button; its Plugins menu row runs the same check) |
| `set-intent` | Set the machining intent | Keeps the material, machine, finish, smallest tool, stock, hardened and square fit in the design, for every rating of it (Plugins menu, a tool for agents; see **Agents and scripts**) |
| `intent` | Show the machining intent | Reads the machining intent kept in the design; changes nothing (Plugins menu, a tool for agents) |
| `intent-edit` | Edit the machining intent | Opens **Set the machining intent** filled with the design's intent (Inspect tab as **Intent**, Plugins menu, **Edit intent** in the panel; see **Edit intent**) |
| `tap-confirm` | Confirm threads | Panel only: keeps the threads the rating proposes for its tap drill holes in the design and rates again (the **Confirm threads** button; see **Tapped holes**) |
| `show-jaws` | Show jaws | Panel only: draws the vise jaws of the ways to hold round the part as `Fixture:` bodies, in one undo step; a second press replaces them (the **Show jaws** button; see **Show jaws**) |
| `make-it` | Make it | Asks three questions about the use of the part, rates the design and makes one page that says how to make it (Plugins menu, a tool for agents; see **Make it**) |
| `step-back` | Back | Panel only: the step before in the tab **Fix** |
| `step-next` | Next | Panel only: the next step in the tab **Fix** |
| `step-why` | Why? | Panel only: shows or hides the whole reason of the step, with its source |
| `step-other` | Other way | Panel only: another way to fix the step, when there is one |
| `make-it-ask` | Ask for the Make it page | Panel only: opens the questions of **Make it** with the last answers (the **Make it** button) |

SolidCraft keeps the panel-only entries out of the Plugins menu; they stay commands for the panel, scripts and agents. Every other entry has a Plugins menu row, `changed`, `set-intent` and `intent` too: `"model_group": false` only keeps their buttons out of the Model tab's Plugins group (SolidCraft 0.60.2 `docs/plugins.md`, "Menu and ribbon entries").

## Use

- **Rate** in the **Machinability** group of the ribbon's **Inspect** tab (**Rate this design** in the Plugins menu) opens the settings dialog, then rates the open design. The **Machinability** panel docks on the right, tall enough for the list (CamCraftLabs#309), and shows, from the top:
  - **Check part** and **Settings**.
  - **One answer** (CamCraftLabs#1386): "Ready to make", "Can be made, but costly" or "Can't be made yet", and under it "2 to fix, 6 to consider". It counts kinds of problems (rules), not places; notes do not count. "Ready to make" stands only when the whole check ran on the design as it is now and its requirement, if it has one, passed. Else the answer is one of these, also in place of "Can be made, but costly", and the tab **Fix** says why:
    - "Not ready: your requirement failed" (see **Pass/fail requirement**).
    - "Not ready: not everything is checked": the requirement needs review; the part is to be hardened but is not steel; there is no spindle speed for the picked machine or no cutting speed for the material; no hole matches a thread that you confirmed or that a face name gives; or SolidCraft did not give the names of all faces (the plugin asks for at most 64 bodies).
    - "Not checked yet": the design, its requirement or its intent changed after the check, the panel shows another open design, or nothing is rated. An undo back to the checked design brings its answer back. When the plugin sees such a change by itself, it writes only this answer and the status. The tab **Fix** can then keep its old text, for example "no problem found", until you press **Check part**: go by the answer on top (CamCraftLabs#1397).
  - **The score** out of 100 and the verdict, in the first row of the tab **All**. SolidCraft shows only about three rows of the table at the top (CamCraftLabs#384), so the answer, the counts and the status have those. When the design has a pass/fail requirement, the row starts with **Passed**, **Failed** or **Needs review** (see **Pass/fail requirement**).
  - **The status:** what the last action did or why it did nothing, in up to three short rows (for example "Rounded 72 corners with R4. Score 39 → 91. Undo to go back.", the issue's example). Errors are shown here too, not only in SolidCraft's message box.
  - **The intent:** in the tab **All**, right under the score, the first rows say what the rating used: "Rated with the design's intent: titanium-6al4v, 3-axis mill, from the top only, finish Ra 0.8 µm, smallest tool 12 mm." or "No intent in the design: rated with the plugin settings (Edit intent)." (see **Edit intent**).
  - **The rest of the rating**, in the tab **All** under the intent: the requirement's verdict when there is one, setups and material, the part (bodies, size, face count), the tools that are no finding, and the ways to hold each setup (`hold <side>: ...`, the best way first with its reason and one thing to watch, CamCraftLabs#1084), each with up to three hints for the work under it (`<side>: Good to know: ...`, CamCraftLabs#1290; the exported report has the rest); scroll the table to see them.
  - **The Fix tab** (CamCraftLabs#1386): one step at a time, a step for each rule that stops the part or makes it costly. It says what is wrong, why, where in plain words ("2 pockets, 1 slot 6 mm wide"), the measured value and the limit, and what the button does. **Fix this** does it; **Back** and **Next** move, select the step's faces and frame them; **Why?** opens the whole reason, the other changes that help and the first source; **Other way** shows a second way, for example a corner relief in place of a round, and **Fix this** then does that one. A step that another one could undo comes after it: a thin wall before the slot beside it is widened, and a slot before its small radius grows. A radius that does not fit in its slot is not offered; the step says how much room it needs, and for an arc of half a circle or more, such as the full round end of a slot, how wide the slot or cut must be. After a fix the tab stays at its step while some of its places are left, and the status counts places ("Fixed. Must-fix places: 17 → 9"). When the fix left corners as they were or made a new finding, the tab says which and why, until you go to another step. A button that cannot work now changes nothing and says so in one plain line; SolidCraft 0.60.2 cannot hide or grey it.
  - **The All tab**, first the buttons for the whole part: **Fix all sharp corners**, **Show jaws**, **Export report**, **Confirm threads** and **Edit intent**. Then **Fix chosen**, **Relieve the corners**, **Relieve to one side**, **Fix all like chosen** and **Show all**, the hole and radius buttons (see **Apply fix: holes and small radii**), then the fix area for the chosen row, then the list. The list has one row per rule with its title, places and the points it takes off ("Sharp inside corner: 72 places, -<points> points"), most points first; under it one row per group of like findings with the page's severity words ("Cannot be made as designed: 72 places (…)"); under a group one row per place ("12. faces 10 and 13 at (18, 26, 2)"). A group of one place shows the place at once. A text longer than 44 characters goes on in the next row; a click on either row is the same click. A part with no finding shows just "No problems found." (CamCraftLabs#337), then a closed "What was checked (17 checks)" row that a click opens to one row per check (a second click closes it), then "Not checked: see docs/machinability.md, section Limits."
  - **The Log tab:** the last 50 runs, newest first (see **Log**).
- **Click a row** to select its faces in the model and frame them. Faces behind others are hard to see: the status then says to set SolidCraft's **Visual Style** to **Wireframe** (a plugin cannot change the view style after its run; SolidCraft applies only a fit or home view). A click on a group opens its places (a second click closes it); a click on a rule shows only that rule's findings, until **Show all**. The fix area then says what **Fix chosen** does to that row, or, for a rule with no automatic fix, its suggested changes (the same as the web page's).
- **Check part** rates the design again with the saved settings. **Settings** opens the dialog.
- **Export report** (CamCraftLabs#574) rates the design again with the saved settings and writes a short Markdown report to send to a shop, `machinability-report.md`, in the work folder: the part, the material, smallest tool, coolant and setups, the score and verdict, the tap of each thread that has a finding, by the kind of its hole (CamCraftLabs#1288), each finding with its faces and fix, and at the end what the model does not say, as questions ([machinability.md](machinability.md#what-a-step-file-cannot-say-camcraftlabs1293)). SolidCraft 0.60.2 gives a plugin no save dialog, no clipboard and no PDF writer, so the report is Markdown in that folder. `machinability analyze --format report` prints the same report.
- **Another open design.** Each open design keeps its own rating. When you switch to another design, the answer is "Not checked yet" and the status says "The panel shows the rating of another open design: press Check part to rate this one." (or "This design is not rated yet: …"); clicking a row of a design rated before draws its own rating again.
- **After an edit**, the answer is "Not checked yet" and the status says "The design has changed since this rating: press Check part." The plugin cannot rate on its own when the design changes (see **Limits**). It compares the shape of the bodies (each body's volume, area and size, from SolidCraft's `inspect.measure`) with the shape it rated, so a click on a finding, a rating or an undo and redo back to the same shape never marks the rating as old; a change that alters a body's volume, area or size does (CamCraftLabs#310). A move that changes none of them, such as moving one slot inside the plate, is not seen (see **Limits**).
- **When a run from the panel fails** (**Check part**, **Fix chosen**, **Fix all like chosen**, **Fix all sharp corners**), the panel says so in plain words, with what to do (CamCraftLabs#315). After a failed rating the status reads "Not rated: the rating did not finish." with the problem and what to do under it, and the old rows are gone. After a failed fix, the rating stays and its status starts "Not fixed, the design is as it was." A corner fix whose check fails after its fillet (for example "the changed part's volume grew by … nothing was changed") is taken back first and says so in the panel too (CamCraftLabs#461). Two failures still show only SolidCraft's message, with the panel left as it was: a hole or radius fix that fails after its edit, which must fail so that SolidCraft rolls the design back; and a run that runs out of memory or fuel, which stops the plugin (the memory check before a rating refuses most of these in plain words, but not every one, and fuel is not checked). From the ribbon, the menu or a script, SolidCraft shows the error in its message box instead: SolidCraft keeps no panel change of a call that fails.

- **After an update of the plugin with SolidCraft left open**, the first ratings say in the status "Plugin updated: restart SolidCraft to finish the update if "could not refresh" still shows above." (CamCraftLabs#462). The banner above the panel, "The plugin could not refresh after the design changed", is SolidCraft's, from the old version's last failed check. Installing an update does not clear it, and neither does **Rate**, which changes no design; a restart does, and so does the next change of the design, which runs the new version's check. A plugin cannot clear it itself. The line shows on each **Rate** until the design changes, also when there is no banner, because a plugin cannot see whether SolidCraft shows one. After an update and a restart it shows until the first design change too.

### Another way to make it

Some parts should not be milled at all (CamCraftLabs#1296). When the plugin sees one, the rows under the score in the tab **All** say "Another way to make it: …", above the setups and the findings: a bent strip with the size of the flat piece to cut and bend, a round part for the lathe, a flat outline to cut from plate, simple pieces to make apart and join, a part to print first, or how much of the block becomes chips. Each says what that way costs. It is advice, takes no points, and is not there when milling is right. **Settings** has **Machines you have**, which puts a way that you can do first, and **First try with little load**. The reply of `rate` has it in `other_ways`. What it looks for and where its numbers are from: [machinability.md](machinability.md#another-way-to-make-it-camcraftlabs1296).

### Apply fix: round sharp inside corners

A MACH-SHARP-CORNER finding is an inside vertical corner sharper than your smallest tool (CamCraftLabs#264). The plugin can round it in the open design with SolidCraft's own fillet, as a fillet step of the design:

- In the panel, **click a row** of the sharp corners, then choose **Fix chosen**: a place rounds that corner, a group every corner of the group, the rule row every sharp corner. **Fix all like chosen** rounds every corner of the chosen place's group (the group's own places, as its row counts them). A list saved by an older plugin has no place numbers: its group fix rounds every finding with the same rule, measured value and limit, which may be more, and the fix area says so; **Check part** makes a new list. When the panel's saved list is there but does not read (a damaged file), a group, a rule row and **Fix all like chosen** change nothing and the status says to press **Check part**; **Fix chosen** on a single place still rounds that one corner, because it needs no list, and a click on such a place says so ("Fix chosen still rounds this place if it is a sharp corner. For the whole list, press Check part: the saved list does not read."). Without the list the plugin cannot tell the place's rule from the row, so a place of another rule is refused only when **Fix chosen** is pressed ("No automatic fix for the chosen finding ..."); nothing is changed. If SolidCraft 0.60.2 cannot read the file at all (no access, not a plain file, too big), it stops the whole run with its own error message, so the panel's sentence does not show; nothing changes. **Fix all sharp corners**, the first button of the tab **All**, needs no click. A row of another rule has no automatic fix: the fix area shows its suggested changes and the fix buttons change nothing.
- **Fix corners** (Inspect tab; **Fix sharp corners** in the Plugins menu and as a tool for agents) asks first, in a dialog: **Only finding number** (0 = every one), **Every finding like number** (0 = off) and **Radius** (0 = the default).
- **The radius** is 1.3 times the smallest tool radius of the settings (3.9 mm with the 3 mm default), the rule's own advice; the dialog takes any radius above 0 and at most 100 mm. Why 1.3 times: [decisions/264-apply-fix.md](decisions/264-apply-fix.md), item 1.
- **What fits is rounded, the rest is named** (CamCraftLabs#461). Before it changes anything, the plugin checks that each chosen corner's walls are wide enough for the radius, at the corner itself: a fillet of radius R takes R of each wall at a square corner, so a flat wall between two sharp inside corners must be at least 2 R wide. A corner that does not fit stays as it was, and so does one that SolidCraft's fillet cannot build (the plugin tries the corners in smaller groups to find it, at most 40 tries). The tab **Fix**, the reply and the **Log** say both: "Rounded 8 of 12 corners with R3.9; 4 at 6 mm wide walls need R3 or less, kept as they were. …". The reply has `corners` (rounded), `chosen`, and `refused` with each corner left, its finding number, position and reason. When no chosen corner can be rounded, nothing is changed: the status line names the corners and why, and the reply has `applied: false`. A single corner fixed on its own may use the whole wall, but then a corner at the other end of the wall has less room: for both, use **Fix corners** with a smaller radius.
- **Checked before it stays.** The rounded corners are one `solid.fillet` in the design. The plugin exports the changed design, rates it again, and keeps the change only when every rounded corner is gone and the volume grew by the fillets. Otherwise it takes the fillet back, so the design is as it was, and the panel's status says "Not fixed, the design is as it was." with the reason. (From the ribbon, the menu or a script the run fails with that reason.)
- **The result.** The panel shows the new rating, and its status counts the places before and after ("Fixed. Must-fix places: 17 → 9"). When corners were left or a new finding came, the tab **Fix** says so in full. The reply's status and the **Log** tab say how many corners were rounded, with what radius, and the score before and after ("Rounded 4 corners with R3.9. Score <before> → <after>. Undo to go back."), and any new finding. The reply has how many findings are gone, still there and new, with the lists and `sharp_corners_left`. The panel's rating is now the fixed design, so you can click another finding and fix again without **Check part**.
- **Undo.** A fix is one step: one **Undo** takes it back. Save the design to keep it, and use SolidCraft's STEP export for the changed STEP.
- **One body.** The round takes a design with one body; rate and fix a design with several bodies one body at a time, or use the CLI (`machinability fix`). The corner relief takes a design with several bodies.

### Apply fix: corner relief

Where a square part has to go into a pocket (a key, a bar, a square insert, a tongue in a slot), a round corner holds it off. A corner relief is a small round cut that goes past the corner, as deep as the pocket: the cutter makes it, and the square part fits (CamCraftLabs#1285).

- **Two shapes.** **Relieve the corners** (`diagonal`) puts the round on the line that halves the corner, through the corner point, so it takes the least out of both walls. **Relieve to one side** (`side`) puts it in one wall and leaves the other one whole; the button takes the shorter wall. Of two equal walls it takes the one that looks less along X, so a square pocket is cut in two opposite walls.
- **In the panel**, both buttons act on the whole chosen row, as **Fix chosen** does: a place, a group or the rule. **Fix corners** has the same in its dialog: **Shape at the corner** (round, on the diagonal, to one side), **Wall that the relief lies in** (`short`, `long` or the number of a face) and **Radius**. Agents use `fix` with `shape`, `wall` and `radius`, or `fix-finding` with `relieve-diagonal` or `relieve-side`.
- **The radius** is 1.3 times the radius of the smallest cutter that reaches the depth: your smallest tool, or the smallest common end mill that is long enough (the depth at most 4 x its diameter).
- **Which fix is first.** The round stays first, and the relief second. The relief goes first when a body of the design, or the same body moved, fits there with a square corner; when the design's intent says that something square goes in (**Edit intent**, `square_fit`); and in a closed pocket whose corners are all sharp and alike and that is deeper than 4 x your smallest tool. It never goes first where it has no room, or when the intent says that nothing square goes in. The fix area then says so, and when to take which.
- **Left as they are**, each with its reason in the reply's `refused`, and together in the tab **Fix**: a corner that is not between two flat walls at about 90 degrees or does not end on a flat floor, one where the wall behind would get thinner than the thin-wall limits or the cut would open the pocket, one without 1 mm of wall left beside the relief, and one on a face that seals (a face with "seal", "gasket" or "O-ring" in its SolidCraft name). The others are relieved.
- **Checked before it stays.** The plugin exports the changed design and rates it again. It keeps the reliefs only when the chosen corners are gone, the part lost their volume and no rule finds more than before; else it takes them back and says why.
- **Several bodies.** Each cut names its own body, so a key that stands in the pocket stays whole. The rating still takes all bodies as one part: a key in its pocket hides walls from the tool, so rate the part without its key.
- **The cost.** The ears can be seen, and they weaken a thin corner under load. One **Undo** takes all of them back. One call relieves at most 150 corners.

### Apply fix: holes and small radii

More findings have an automatic fix (CamCraftLabs#312, #573). Each is one ordinary SolidCraft edit, made on the row you clicked last, and each button fixes only rows of its own rule:

| Rule | Button | What it does |
|---|---|---|
| MACH-HOLE-FLAT-BOTTOM, MACH-HOLE-DEEP | Make it a through hole | Cuts the floor away (`solid.cylinder`, the hole's diameter) when it is at most 3 mm from the other side ("a few mm" in the issue); else refused with the distance. A deep hole made through is still deep: drill it from both sides. |
| MACH-HOLE-DEEP | Shorten the hole | Fills the bottom of a flat-bottom hole (`solid.cylinder`, join) so that it is as deep as the rule's limit, 3 x D by default (0.01 mm less, so the check after does not find it again). |
| MACH-HOLE-SIZE | Smaller common drill, Larger common drill | Moves the hole's wall (`solid.offset_face`) to the nearest common drill size below or above, of the same series as the rule (0.1 mm steps to 3 mm, 0.5 mm steps to 32 mm, 1/64 inch steps, metric tap drills, number and letter drills). A hole with a drill-point bottom is refused: change it in the feature that made it. |
| MACH-SMALL-RADIUS | Grow the radius to the tool | Sets the radius of the Fillet feature that made it to the smallest tool radius of the settings (`timeline.edit`). Every edge of that Fillet feature grows with it. Refused, with the feature named, when the radius was made by another feature (a sketch arc, a cut) or SolidCraft does not say which feature made it (a body imported from STEP); then change the radius where it was made. |
| MACH-EDGE-ROUND | Chamfer instead of the round | Turns the Fillet feature that made the round into a Chamfer feature of the same edges (`timeline.redefine`), 45 degrees and as wide as the radius along each face, so its edges are where the round's were and a 90 degree chamfer mill cuts it in one pass (a tool line, no finding). Every edge of that Fillet feature becomes a chamfer. Refused, with the reason, when the faces do not meet at 90 degrees, the round turns a corner (torus or sphere faces), no tool direction meets the chamfer at a stock chamfer-tool angle, or the round was not made by a constant-radius Fillet feature that picks edges. |
| MACH-DEEP-NARROW | Widen to a common cutter | Moves every upright wall and round end of the slot back into the material by the same amount (`solid.offset_face`), until the slot is as wide as the smallest common end mill (whole millimetres from 1 to 25, and 1/16 to 1 inch) that is wider than the slot and reaches its depth within the rule's ratio, 4 x by default. Refused, with the wall and its thickness, when a wall behind the slot would get thinner than the thin-wall limits (1 mm, height at most 12 x the thickness, by default), or when a face beside the floor is not an upright wall or a round end. |

- **No drill-point bottom.** The issue's "Make it a drill-point bottom (118°)" is not offered. A `solid.cone` cut at the floor gives a cone face with no seam edge, which the plugin's STEP reader cannot read back ("a closed band without a seam edge"), so the check after the fix cannot run and SolidCraft rolls it back. It can come back once the reader reads such faces.
- **Where.** The seven buttons are in the **All** tab, under **Fix chosen**; **Fix this** in the **Fix** tab runs the one that fits the step. They act on the row you clicked last; a group or rule row means its first finding. They always show, also when none of them applies: SolidCraft 0.60.2 and 0.61.0 cannot hide or grey a panel's button ([decisions/309-panel-screenshot-evidence.md](decisions/309-panel-screenshot-evidence.md)). On a row of another rule they change nothing and say why.
- **Which fix applies.** A click on a row of these rules puts in the fix area what each fix would do on that finding (with the sizes), or why it cannot. For a rule with no automatic fix (MACH-THIN-WALL, MACH-UNDERCUT, MACH-TRAVEL and the others) the fix area gives the rule's suggested changes as text.
- **Refused.** A button pressed on a row of another rule, or a fix that cannot be done there, changes nothing; the status line says why ("… not applied: … The design is as it was."), and the reply has `applied: false` and `why`.
- **Checked before it stays.** After the command the plugin exports the design, rates it again and keeps the change only when the finding is gone and the volume changed by the fix's own amount (a grown radius: at least its own arcs' and at most every arc of that radius; a chamfer the same, with every round of that radius). Else the call fails and SolidCraft takes it back.
- **Undo.** One **Undo** takes a fix back. The panel then shows the new rating, as after a corner fix.
- **Agents and scripts** use `fix-finding` with `action` (`through`, `shorten`, `smaller-drill`, `larger-drill`, `grow-radius`, `chamfer-edge`, `widen-slot`, `relieve-diagonal`, `relieve-side`) and `finding` (its number in the rating) or `near` ([x, y, z] in mm: the finding of the action's rules nearest that point, within 10 mm; for a hole, its axis). The reply of `rate` lists in `fixes` what each fix would do on each finding.

### Settings

These are the same settings, lists and defaults as the CLI and the web page (the shared `machinability` library, CamCraftLabs#261, #276, #289): with no settings changed the plugin gives the CLI's `analyze` result for the same part, which CI checks on the demo part and the slot plate (`plugin_ci.py parity`).

| Setting | Default | Meaning |
|---|---|---|
| material | aluminum-6061 | Material of the part, by name from the shared list; it sets the material factor of the score |
| coolant | As the machine | Coolant: as the picked machine says (flood when it does not), or flood, mist, air or dry |
| directions | Top only (+Z) | Directions a setup may face: top only, six sides (±X, ±Y, ±Z), or six sides and the 45 degree directions (3+2) |
| hardened | off | The part is hardened after machining (steels only): turns on MACH-HARDEN (sharp inside edges with floor edges, blind holes, a thin section beside a thick one) |
| own (Machines you have) | empty | The machines that are there, for example `lathe, vise`, of mill, lathe, press, vise, saw, waterjet, laser and printer: another way to make the part that these can do comes first |
| prototype (First try with little load) | off | The advice can say to print the part first |
| tool_min_radius | 3 mm | Smallest end mill radius you have (0 < r ≤ 100 mm) |
| stock | No limit | Stock size: **No limit**, or **Enter the stock size** for the X, Y and Z fields |
| travel (Machine) | No limit | Machine travel: **No limit**, a machine from the shared list (its travel and coolant), or **Enter the travel** for the X, Y and Z fields |
| verbose (Debug) | off | Writes each run's memory use to SolidCraft's plugin log (the Log tab has it always) |
| vise_width | 101.6 mm (4 in) | Width of the vise jaws; the ways to hold offer a vise while the two gripped faces are no farther apart (1 < w ≤ 10000 mm); a 6 in vise is 152.4 mm (CamCraftLabs#1084) |
| requirement (Pass/fail requirement) | empty (keep the design's) | The design's pass/fail requirement; see below. Kept in the design, not with these settings |

The plugin keeps the settings for the next rating. A design that keeps a machining intent (material, machine, finish, smallest tool, stock, hardened, square fit; see **Machining intent**) is rated with the intent's values for the fields it sets, in place of these; coolant, machine travel and the log stay these settings.

### Edit intent

Two people who rate the same design with different settings get different results. The machining intent keeps the settings that belong to the part inside the design (CamCraftLabs#396; the idea is from qsmits/go-no-go, Apache-2.0, no code taken), so every rating of that design uses them, on any computer. Its fields are in **Machining intent**, under **Agents and scripts**.

**Edit intent** in the panel's tab **All**, or **Intent** in the ribbon's **Inspect** tab, opens **Set the machining intent** filled with the design's intent; a field the design leaves out is empty, which keeps it. When the design has no intent, the dialog opens with your settings (material, finish, smallest tool diameter = twice the tool radius, stock, and the tool directions when they are one of the intent's machines), so **OK** without a change rates as before. When the design's intent does not read, the dialog opens with **Remove fields** set to `all`. **OK** keeps the intent in the design as one undo step, and the panel's status says to **Check part**: the rating shown was made with the old intent. The intent is saved in the `.sc` file, so it survives save and open and goes with the design; the [web page](machinability.md) reads the same fields from a dropped `.sc` into its settings.

Every rating and fix says in the first rows under the score (tab **All**) which settings it used: "Rated with the design's intent: …" or "No intent in the design: rated with the plugin settings (Edit intent).". A fix rounds with 1.3 times the intent's tool radius.

### Pass/fail requirement

A design can carry what it must meet to be made, for example `score>=70 setups<=2 no "cannot be made"` (CamCraftLabs#398; the idea is from qsmits/go-no-go, Apache-2.0, no code taken). Each rating then says at a glance whether the part still meets it: when it does not, the answer on top is "Not ready: your requirement failed" and never "Ready to make", and the tab **Fix** gives the terms. The first row of the tab **All** starts with the verdict, before the score ("Passed. Score 100 of 100: easy."), the rows under it give the terms that decided it (on the slot plate test part: "Failed. Score 39 of 100: impossible on 3-axis as designed.", then "Requirement failed: score>=70 (score 39), no "cannot be made" (72 findings cannot be made as designed)."), and the reply of `rate` (and of each fix, under `rating`) has it in `requirement`.

**Give it** in the **Pass/fail requirement** field of the rating dialog (**Rate**, or **Settings** in the panel, which shows the design's line), or as `requirement` in a call of `rate` (`machinability.rate` for an agent). An empty field keeps the design's requirement; `none` removes it. A line that does not read is refused before anything is rated, with what is wrong ("`faces` is not a term; write score>=70 setups<=2 no "cannot be made""). **Check part** in the panel uses the design's line.

**Where it is kept.** In the design itself, as the plugin's own data (SolidCraft's design storage, `storage@0.1`): it is saved in the `.sc` file, goes with the design to another computer, and each open design has its own. Storing a new line is one undo step; a rating that keeps the line changes nothing in the design. Agents and scripts read it with SolidCraft's `storage.get {"plugin": "machinability"}` (`document.requirement`). The settings above stay yours, for every design.

**The syntax.** Terms separated by spaces (a comma or the word `and` may separate them too); every term must hold. Words are not case-sensitive. At most 200 characters.

| Term | Holds when |
|---|---|
| `score>=N` (also `>`, `<=`, `<`, `=`) | The score, as the panel shows it (a whole number), compares so with N |
| `setups<=N` (also `>=`, `>`, `<`, `=`) | The number of setups compares so with N |
| `no "cannot be made"` (or `no will_fail`) | No finding is "Cannot be made as designed" |
| `no costly`, `no note`, `no unsafe` | No finding has that severity |
| `no MACH-…` (a rule id, for example `no MACH-THIN-WALL`) | No finding of that rule |
| `no findings` | No finding at all |

**The verdict.**

- **Failed** when any term does not hold. The terms that failed are named, with the value ("score 39", "3 setups", "2 findings of MACH-THIN-WALL").
- **Needs review** when no term failed but one cannot be decided from this rating: `no MACH-STOCK` with no stock size given, `no MACH-TRAVEL` or `no MACH-NEAR-TRAVEL` with no machine travel, `no MACH-THREAD` with no thread, `no MACH-FINISH` with no finish finer than the standard one. Those rules did not run, so their findings are not rated; give the setting and rate again. A line in the design that no longer reads (written by something other than the plugin) is also **Needs review**, with the reason.
- **Passed** when every term holds.

`rate`'s reply: `"requirement": null` when the design has none, else `{"text", "verdict": "passed" | "failed" | "needs_review", "label": "Passed" | "Failed" | "Needs review", "summary", "checks": [{"clause", "verdict", "why"}]}`.

After an edit the panel says the rating is out of date ("The design has changed since this rating: press Check part."), and its verdict is the old design's until you rate again: the listener that marks the change cannot rate (see **Limits**).

### Tapped holes

A STEP file has no thread data, so a rating finds the tapped holes from their size (CamCraftLabs#616). Each hole whose diameter is the tap drill of a thread (the metric, number and letter tap drills of MACH-HOLE-SIZE) is grouped by that thread, and the last rating rows list the groups: "Tapped holes: looks like a tap drill for M5 x 0.8 (3 holes)." This is a proposal only: it costs no points and runs no check.

**Confirm threads** in the panel keeps every proposal of the rating shown in the design (the plugin's design storage, key `tapped`, a list of thread names; one undo step) and rates again. Each hole of a confirmed thread is then checked by MACH-THREAD: a full thread of 2 x the thread diameter (MIL-HDBK-727, p. 4-97), and in a blind hole the room for the tap below it. A plug tap is the first choice, a bottoming tap only when a plug tap has no room; the finding gives the deepest full thread the hole allows with each. The clearance below the thread is the handbook's for 1/4-20 (10.2 mm with a plug tap, 5.8 mm with a bottoming tap); for the other threads, the metric ones and the inch sizes the plugin has no table value for, it is 5 pitches with a plug tap and 1.5 with a bottoming tap. The finding also names the tap by the kind of the hole: a spiral-point tap for a through hole, a spiral-flute tap for a blind one, a plain hand tap by hand (CamCraftLabs#1288). Scripts call `machinability.tap-confirm` with `thread` ("M5 x 0.8, 1/4-20") to confirm named threads, or `remove` (thread names, or `all`) to take them out.

A hole whose SolidCraft face name reads as a thread with a standard tap ("M6x1", "Tapped hole 1/4-20 UNC") is checked as that thread at once, with no proposal: SolidCraft gives a plugin no hole feature data, so the face name is what the design can say.

The reply of `rate` has the groups in `tapped` (each with `thread`, `from` `geometry` or `feature`, `confirmed`, `text` and its holes, with the deepest full thread with a plug tap and with a bottoming tap of a blind one) and the threads **Confirm threads** would keep in `tapped_proposed`.

### Show jaws

**Show jaws** (the panel's button, the entry `show-jaws`, `machinability.show-jaws` for scripts and agents) draws the vise jaws that would hold the part in the setup whose side the jaws close on (CamCraftLabs#1085). There are four kinds of jaw, sized for a 4-inch vise (`data/machinability/jaws-4in.json`): **plain** (a flat face), **step** (for a low part: its step carries the part high in the jaws, as the ways to hold offer them when the part is at most 4 x `min_grip` tall), **V** (a 90 degree groove for round stock) and **soft** (two blanks at the outline's width, for a part with no pair of parallel faces to close on: the shop still has to mill them to the part's own shape, CamCraftLabs#1294). The button draws the jaws of the first way to hold that is a pair of jaws: the first setup whose ways to hold include one, and the kind that way suggests; the soft jaws are suggested last of all, only when no other kind of jaw fits the part. A script or an agent names the setup with `setup` (its side, as the panel's `hold <side>:` rows do) and the kind with `jaws` (`plain`, `step`, `v` or `soft`); either field may be left out and the suggestion fills it.

![The three kinds of vise jaws the plugin draws as cut shapes, plain, step and V, each from above and from the front, to scale from the sizes of the 4 in jaws; the soft jaws are two blocks at the outline's width, drawn as a plain pair](images/show-jaws.svg)

The jaws are bodies named `Fixture: ...` (the fixed jaw and the movable jaw; the V kind draws the fixed jaw and `Fixture: V jaw`, its groove cut in that one body). Drawing them is one undo step: **Undo** takes the jaws away. A second press replaces the drawn jaws, again as one step, so a change of kind or setup never leaves the old jaws behind. A `Fixture: ...` body of your own stays: only the jaws that the plugin drew are taken away.

Where the jaws sit: plain jaws, and V jaws on a standing bar, end level with the top of the faces they hold, as with the part on parallels, so they do not stand in the way of the tool; a part higher than the jaws stands on the bed of the vise. Step jaws carry the part on their step. The soft jaws close on the two opposite sides of the part's outline at its outermost points, square to those sides, and open no farther than the vise of the settings; their grip is what both of them touch, and a side that leans or is round counts with its whole face. What is drawn are blanks that touch the part at its outermost points only. The shop still has to mill them to the part's own shape, from blocks that reach further in than the drawn ones; the drawing shows where they sit, not the milled faces, and the status line says that they are blanks. The jaws close only on faces that no later setup cuts, as the ways to hold say.

The plugin never cuts the part: when the jaws would overlap it, the call refuses with the depth and the number of faces it would cut into, and the design stays as it was. It also refuses, with the reason, when the design holds no part, when the setup's ways to hold have no pair of jaws (for example a setup that machines its own sides), when the part has no face pair the jaws could close on, when the soft jaws have no two opposite sides of the outline to close on (they are cut, too small for the grip, share less length along the jaws than the grip, or a later setup cuts them), when step jaws would need a part narrower than twice the depth of the step (12.7 mm), when the V jaws meet a part that is not round stock or a bar too thin or too thick for them, when the faces are further apart than the vise of the settings opens, or when the jaws would touch less of the height than the grip of the settings. A press of the button that is refused gives its reason, and what to do, in the panel's status line, and jaws of an earlier press stay. When the jaws are drawn, the status line says so: "plain jaws drawn on top, covering faces 1, 3; grip 20 mm high, 60 mm long."

The rating and the check that follows a press ignore the bodies whose name begins with `Fixture: `, with the space: drawing the jaws does not mark the rating out of date, and the fixes work on the part alone (CamCraftLabs#1250). Moldability and Make Parametric see the part alone only in versions after Moldability 0.3.8 and Make Parametric 0.2.0. Those two versions and older ones count the jaws as part of the design, so undo the jaws before you use them.

**Show jaws** uses the settings of the rating: the intent kept in the design comes before the plugin settings, as for **Rate** (CamCraftLabs#1273).

### Make it

The **Make it** tab (CamCraftLabs#1295) says how to make a small part, one way, for a person who has never made one: [machinability-make-it.md](machinability-make-it.md) describes the page. The **Make it** button asks at most three questions (a heavy load, wet, something slides on it; **Not sure** is an answer), rates the design again and fills the tab, one row for each line. A click on a line opens its why and its source, and a second click closes it. The same page with the jaws drawn is written to `machinability-make-it.html` in the work folder: open it with a web browser and print it, on one side of Letter or A4. With no answer the material is the one of the settings or of the design's intent. A new rating empties the tab, so an old page never stands beside a changed part. A design with more than 150 faces is refused.

### Log

The panel's **Log** tab lists the last 50 runs of **Rate**, the fixes and their buttons, newest first: the time (UTC), the entry, the bodies, the faces, the memory used of the limit, the seconds taken and the result or the error in plain words. **Save the log to a file** writes them, oldest first, to `machinability-log.txt` in the work folder, to attach to a bug report (SolidCraft gives a plugin no clipboard). A run that SolidCraft stops (out of memory or fuel, or cancelled) leaves no line: SolidCraft keeps a run's settings and files only when it ends well. A run that worked but whose line could not be stored stands as it is (a fix is not taken back); only SolidCraft's plugin log then has a line ("the … run worked but is not in the panel's Log tab"), not the panel's Log tab.

## Agents and scripts

SolidCraft lists every entry of an installed plugin as a tool for agents and MCP clients, `machinability.<entry>`, with its input schema as the tool's arguments; a tool call opens no dialog, runs with the grants of the install and is one undo step (SolidCraft `docs/plugins.md`, "Plugins as tools for agents"). So an agent that models a part can check it after each modelling stage (CamCraftLabs#395; the idea is from qsmits/go-no-go, Apache-2.0, no code taken). Scripts call the same entries with `solidcraft-cli exec machinability.<entry> '<params>'` or `plugin.run`.

| Tool | Arguments | Reply |
|---|---|---|
| `machinability.rate` | Optional: the rating settings (see **Settings**) and `requirement` | The rating: [rate.schema.json](schemas/machinability-plugin/rate.schema.json) |
| `machinability.set-intent` | Optional: `material`, `machine`, `finish_ra`, `tool_min_diameter`, `stock_x`, `stock_y`, `stock_z`, `hardened`, `square_fit`, `remove` | `{"intent": {...} or null, "changed": true or false}`: [intent.schema.json](schemas/machinability-plugin/intent.schema.json) |
| `machinability.intent` | None | `{"intent": {...} or null}`, and `error` when the stored intent does not read: [intent.schema.json](schemas/machinability-plugin/intent.schema.json) |
| `machinability.fix` | `finding` (its number), `like`, `radius`, `shape` (`round`, `diagonal` or `side`), `wall` | What changed, and the new rating under `rating` (see **Apply fix: round sharp inside corners** and **Apply fix: corner relief**) |
| `machinability.fix-finding` | `action` and `finding` or `near` | What changed, and the new rating under `rating` (see **Apply fix: holes and small radii**) |
| `machinability.show-jaws` | Optional: `setup` (a setup's side) and `jaws` (`plain`, `step` or `v`) | `jaws` (the kind, the side, the faces covered, the grip's height and length, the bodies drawn) and `status` (see **Show jaws**) |
| `machinability.make-it` | Optional: `load`, `wet`, `slide` (each `yes` or `no`) | The rating, the page under `make_it` (`machinability-worksheet/1`), and the name of the written file in `saved` (see **Make it**) |

**The rating** (`rate`, and `rating` in a fix's reply) is the object of [rate.schema.json](schemas/machinability-plugin/rate.schema.json), `reply_format` 1: `score` (0 to 100), `verdict`, `setups` and `setup_directions`, `material`, `finding_count` and `findings`. Each finding has its `rule_id`, `severity`, `what`, the SolidCraft names of its `faces`, its point `at` (mm), its panel `row`, and `fix_calls`: the calls that fix it, ready to send, the one to take first at the head, such as `{"entry": "fix", "params": {"finding": 3}}` for a sharp inside corner or `{"entry": "fix-finding", "params": {"action": "shorten", "finding": 5}}` for a deep hole. An empty `fix_calls` means no automatic fix; `fixes` says why for the hole and radius rules, and the web page's suggested changes are in the panel. `requirement` is the verdict of the design's pass/fail requirement (see **Pass/fail requirement**), and `intent` the settings used and where each came from. A field may be added without a new `reply_format`; one removed or renamed, or a changed type, raises it. CI checks every reply of the test parts against the schema (`tests/agent.rs`).

### Machining intent

The intent is what the part is to be made with, kept in the design itself beside the pass/fail requirement (SolidCraft's design storage): it is saved in the `.sc`, goes to another computer with the design, and every rating of the design uses it, whoever rates it and whatever their own settings say.

| Field | Value |
|---|---|
| `material` | A material id of the rating dialog's list, for example `aluminum-6061` or `stainless-304` |
| `machine` | `3axis` (a 3-axis mill, from the top only), `6` (a 3-axis mill, the part turned to any of its six sides), `3+2` (the six sides and the 45 degree directions), `4axis` (a 4-axis indexer around X), `4axis-b` (around Y): the tool directions of the CLI's `--directions` |
| `finish_ra` | The required surface finish, Ra in micrometres (0.01 to 50), as the CLI's `--finish`: finer than 3.2 runs MACH-FINISH |
| `tool_min_diameter` | The diameter of the smallest end mill, mm (above 0, at most 200): the rating's smallest tool radius is half of it |
| `stock` | The stock block, X, Y and Z in mm (`stock_x`, `stock_y`, `stock_z` together in `set-intent`) |
| `hardened` | `true`: the part is hardened after machining, so a steel gets MACH-HARDEN; `false`: it is not (`yes` or `no` in `set-intent`, empty keeps it) |
| `square_fit` | `true`: something with square corners goes into the pockets, so the corner relief is offered before the round; `false`: nothing square, so the round stays first (`yes` or `no` in `set-intent`, empty keeps it) |

- **`set-intent`** sets the fields it is given and keeps the others; an empty text or a 0 keeps a field too, so its dialog (Plugins menu) changes only what you fill in. `remove` takes fields out: `"finish_ra stock"`, or `all`. Every value is checked before anything is stored, and a bad one is refused with the field named ("machine: `5axis` is not one of 3axis, 6, 3+2, 4axis, 4axis-b"). Storing a new intent is one undo step; a call that changes nothing (`changed: false`) adds none.
- **`intent`** reads it, and changes nothing. Scripts can also read it with SolidCraft's `storage.get {"plugin": "machinability"}` (`document.intent`).
- **A rating uses the intent first.** Each field the design's intent sets is used in place of the plugin's setting; the others come from the settings (or their defaults). The reply's `intent` gives the values used and, in `from`, `design` or `settings` for each, and `design` the design's own intent (`null`: none). The panel's first rows under the status say "Rated with the design's intent: …", or "No intent in the design: …" (CamCraftLabs#396). The fixes rate the fixed design the same way. To rate with other values, change the intent.
- **After `set-intent`** changes the intent, the panel still shows the rating made before, and its status says so; rate again. **Edit intent** in the panel opens this dialog filled in (see **Edit intent**).

### An example flow

1. `machinability.set-intent {"material": "aluminum-6061", "machine": "3+2", "tool_min_diameter": 6}` once, when the part is started.
2. Model a stage, then `machinability.rate {"requirement": "score>=70 no \"cannot be made\""}` (the requirement is kept in the design too, so the next ratings need `{}` only).
3. Read `score`, `requirement.verdict` and the `findings`. For a finding with `fix_calls`, send one: `machinability.fix {"finding": 3}`. Its reply has `applied` and the new rating under `rating`.
4. Rate again after the next modelling stage, and so on. **Undo** takes any fix or intent change back, one step each.

## Panel screenshots

The panel on the two parts of CamCraftLabs#309's list, each rated with the shared defaults
(top only, 3 mm smallest tool radius):

| Part | Panel | Whole window |
|---|---|---|
| The slot plate of CamCraftLabs#263 (`tools/solidcraft-parts/designs/slot_plate.sc`) | [309-slot-plate-panel.png](panel/309-slot-plate-panel.png) | [309-slot-plate-window.png](panel/309-slot-plate-window.png) |
| The demo part of CamCraftLabs#267 (`tools/solidcraft-parts/designs/machinability_demo.sc`) | [309-demo-part-panel.png](panel/309-demo-part-panel.png) | [309-demo-part-window.png](panel/309-demo-part-window.png) |

Taken 2026-12-11 in SolidCraft 0.61.0 headless (Linux, Xvfb, control channel) from the plugin code
of commit `10e82b5f`, installed with the Install screen's approvals; the panel is resized to 900 pt
because a fresh Linux install opens it at about 300 pt and clips it. They are older than two
changes: long rows of the list ended in "..." then and now go on in the next row, and there was no
**Edit intent** button. New ones are still to be taken (CamCraftLabs#309). How and why:
[decisions/309-panel-screenshot-evidence.md](decisions/309-panel-screenshot-evidence.md).

## Limits

- **The STEP file must be 1 MiB or smaller.** SolidCraft lets a plugin read at most 1 MiB of a file. A larger design gives SolidCraft's read error. To rate it, export it to STEP and use the CLI or the web page.
- **Time and memory.** A rating is a SolidCraft job, so it may run up to ten minutes. Each rating writes the memory it used to the reply's `usage` and the panel's Log tab, and, with the **Debug** setting, to the plugin log (`machinability: N faces, usage {...}`). The CI workflow prints that and the time of each test part. In CI the 500-face test part (`many_faces`) peaked at 48.5 MiB and took about 9 s, the demo part (56 faces) 45.5 MiB and about 1 s, and slot_plate (78 faces) 18.1 MiB, all below half the 512 MiB request and inside the 30 s limit. CI fails when a rating passes half the request. SolidCraft 0.60.2 does not let this plugin read its fuel.
- **No re-rating on change.** SolidCraft runs a `design.changed` listener as read-only, with a fixed budget that no setting raises: 1,000,000 fuel, 16 MiB of memory and 100 ms (SolidCraft `docs/plugins.md`, "Design revisions and notifications"). A listener cannot export STEP, so it cannot rate. It only marks the panel as out of date, after one read-only `inspect.measure` when the design's token is not the rated one. What a run costs differs by machine, and on macOS arm64 starting the plugin is most of it: a run's `usage.fuel_consumed` counts the component's instantiation and its entry together (SolidCraft v0.60.2 `crates/craft-plugin-wasm/src/native.rs` gives the store its fuel before it instantiates the component), the whole listener runs measured 114,148 to 299,521 of the 500,000 the CI step caps them at on the Linux runner, and 440,400 to 623,706 of the fixed 1,000,000 on macOS arm64 (CamCraftLabs#384; the table and the reproduction are in `docs/decisions/384-listener-fuel-figures.md`). The listener fits the fixed limit on both platforms: it reads only a small record of its own and the few fields of `inspect.measure` it compares (CamCraftLabs#384: in 0.2.0 it ran out of fuel after **Rate** and **Fix chosen**). CI runs it with half that fuel (`plugin_ci.py listener`) on the memory test parts and on a part of eight separate bodies (`ci/listener-parts/eight_bodies.json`), whose record lists the 8 rated designs the plugin keeps at most. The step fails unless that part's rating names all eight bodies, and it prints the fuel each listener run used beside its 500,000 budget (the `usage` of SolidCraft's `plugin.run` reply). That cap is the CI runner's check and passes there with room; on macOS arm64 the eight-body part is over it (623,706) and still under the fixed 1,000,000. A record the listener cannot read is logged in SolidCraft's plugin log, and the panel asks for **Rate** again.
- **The shape, not the token.** SolidCraft gives the design a new token on every committed edit call, and the plugin's own **Rate** and row click are edit calls, so the token cannot tell a click from a change. Two designs with the same bodies, volumes, areas and sizes to 0.0001 count as the same shape.
- **Faces are matched, not passed through.** The plugin reads the STEP file, so it matches its faces to SolidCraft's by kind, area, normal, radius and position. A face with no match is still listed in the row by its STEP face number, but a click cannot select it.
- **Surfaces.** Planes and cylinders are exact. Other surfaces are meshed numerically, as on the web page.
- **One rating at a time.** The STEP file in the work folder is replaced on each rating.

## Troubleshooting

| Message | What to do |
|---|---|
| The plugin could not refresh after the design changed (SolidCraft's banner above the panel) | Right after an update of the plugin, this is the old version's last failure: restart SolidCraft, or change the design (see **Use**, "After an update of the plugin"). If it comes back after a change of the design, the installed version's own check failed: SolidCraft's plugin log has the reason. |
| permission denied (`file` group or `work-folder-for-step-export` folder) | Install again and approve the `file` group and a folder for `work-folder-for-step-export`. |
| the design has no body to rate | The design is empty or holds only sketches. |
| material 'x': use one of … | Pick a material from the list. |
| stock: give X, Y and Z above 0 and at most 100000 mm, or all three 0 for none | Give all three sizes, or set all to 0 (machine travel likewise). |
| the design has changed since it was rated; rate it again | A body was removed after the rating; press **Check part**. |
| click a sharp corner in the panel's findings first | **Fix chosen** and **Fix all like chosen** act on the row you clicked last. |
| No automatic fix for the chosen finding … | The chosen row is of another rule; its suggested changes are in the fix area above the list. Nothing was changed. |
| the design has changed since it was rated; press Check part and click the corner | The geometry changed after the rating (an edit, or an undo of a fix); finding numbers may have changed. The fix button changed nothing; this line is in the panel's status, and the reply has `applied: false`. |
| Rounded n of N corners with R…; n at … mm wide walls need R… or less, kept as they were | The others are rounded. For the ones left, use **Fix corners** with the radius the message gives, when your tool can cut it. |
| Rounded none of the N corner(s) with R…: n at … mm wide walls need R… or less. The design is as it was. Details: … | The radius fits none of the chosen corners; use the radius the message gives. The design is as it was. |
| Rounded none of the N corner(s) with R…: … SolidCraft's fillet said: … | SolidCraft's fillet could build none of the chosen corners; the design is as it was. |
| Relieved n corners with R…; n corners are as they were: … | The others are relieved. Each corner left has its reason; a smaller **Radius** or the other wall may fit. |
| Relieved none of the N corner(s): … | No chosen corner has room for the relief; the design is as it was. |
| the part has no MACH-SHARP-CORNER finding to fix | Nothing to round. |
| after the fix the check still finds sharp corners … nothing was changed | SolidCraft's fillet did not remove the corner (for example, a radius too small for the tool); the design is as it was. |
| the changed part's volume grew by … nothing was changed | The fillet did not add the material it should; the design is as it was. |
| the fix takes a design with one body | See **Apply fix**. |
| SolidCraft found none of this finding's faces; its row names them instead | No face of that finding was matched, so read the faces in the row. |
| this design is too large for the plugin's memory: rating it needs about N MiB … | The plugin estimates the memory before it rates, and the design does not fit. Export it to a STEP file and rate it with the command-line tool or the web page. |
| Machinability … needed more than the N MiB of memory allowed (SolidCraft's message) | The plugin was installed without approving its memory request, or SolidCraft's ceiling is lower. Install the plugin again and approve the memory, or raise **Max plugin memory (MiB)** in **Preferences > Plugins**. |

## Texts and languages

Each text that the plugin itself shows (buttons, dialogs, status, rating rows, log, errors, the name and text of each command) is in the catalog `crates/machinability-plugin/src/text/en.rs`, under a stable id (CamCraftLabs#711), as in the [Moldability plugin](moldability-plugin.md#texts-and-languages). The code asks for it with `t("status.rated")`, `tf` when it has `{name}` placeholders, or `tn` when it has a form for one and a form for more. `tests/text.rs` fails when a text is written in the code, an id has no text, or a text has no use.

- **A new language** is one file like `en.rs` and one line in `CATALOGS` (`src/text.rs`). A text it does not have, or an unknown language, gives the English text. We ship our own translations, made with the terms of `data/glossary/`; a catalog that no native reader has reviewed says so.
- **The language** is English until SolidCraft's plugin API gives the user's; `language()` in `src/text.rs` is the place to read it, and `machinability::text::language()` for the findings.
- **Findings** come from the `machinability` crate, for the command-line tool and the web page too. What the shape checks say (walls, pockets, corners, holes, edges, drafts, angles, reach and setups, vise grip, waste), the coolant, finish, 3D finishing, hardening, thread and sheet-metal checks, the tap drill matches, the corner, hole, radius, chamfer and slot fixes, the material, stock, travel and spindle speed checks, the workholding plan, the summary and the problem counts, the verdict, the names of the sides, the score table, the finding card in Markdown, the static page, the text and Markdown reports, the messages of the command line, the MCP tools with their inputs and errors, the mistakes in the rule and material tables, the descriptions of the pictures, the errors of the settings, the STEP reader and SolidCraft, and the shop report headings are in its own catalog, `crates/machinability/src/text/en.rs` (the texts are in `en/`, in three files by the first letter of the id); the code asks with `tr!("wall.what", face = id, t = f2(t))`. `crates/machinability/tests/text.rs` refuses a text in the code of that crate.
- **Not in a catalog yet:** the severity words of the `findings` crate, and in the data files the titles, reasons and suggestions of the rules, the finish descriptions and second processes of `finish.json`, and the material and machine names with their notes and sources.
- **Never translated:** the words of a pass/fail requirement, field names, and the lines for SolidCraft's log.

## Build

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-tools --version 1.243.0 --locked
crates/machinability-plugin/package.sh target/machinability-plugin/machinability
solidcraft-cli plugin check target/machinability-plugin/machinability
solidcraft-cli plugin test target/machinability-plugin/machinability --require-cases
python3 crates/machinability-plugin/ci/plugin_ci.py zip target/machinability-plugin/machinability target/machinability-plugin/dist
```

`package.sh` builds the component, `plugin.json` and the plugin's own test cases. The CI workflow, the `machinability_plugin` job of `.github/workflows/ci.yml` (CamCraftLabs#860 folded it from `machinability-plugin.yml`), also adds one case per test part of `data/machinability/expected.json`, whose expected reply is the CLI's result on the same SolidCraft design, and one case per memory part (`tools/solidcraft-parts/machinability_demo.json`, the demo part of CamCraftLabs#267, and `many_faces.json`, about 500 faces). It runs every case through SolidCraft headless and fails when a rating's memory passes half of the manifest's request (`plugin_ci.py usage`). It then installs the release zip into a scratch plugins folder, approving the memory request as **Install** does, and rates a design with it. Last, `plugin_ci.py sequences` clicks through the panel with the installed zip: each file of `crates/machinability-plugin/sequence-tests/` is several entries and commands (rate, a row click, a fix, Undo, `inspect.measure`) on one open design in one SolidCraft session, because a `plugin test` case is one call on a fresh design. A sequence may start with the user data of an older version (`user_data`): `update-without-restart.json` checks so that the first ratings after an update say to restart SolidCraft, and that a design change ends it.
