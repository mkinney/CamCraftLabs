# machinability plugin for SolidCraft

A SolidCraft plugin that rates the open design the way the [machinability tool](machinability.md) does. It gives the same score, verdict, setups, deductions and findings as the CLI, the MCP server and the web page (CamCraftLabs#220). It runs inside SolidCraft, with no AI and no network. Its design decisions are in [decisions/220-machinability-plugin.md](decisions/220-machinability-plugin.md).

## Install

You need SolidCraft 0.60.2 or newer (desktop). The plugin's own README has the same steps for users, one action per step through SolidCraft's screens, with short **Use it**, **Update / remove** and **Troubleshooting** sections ([release/solidcraft-machinability/repo/README.md](../release/solidcraft-machinability/repo/README.md), published as the README of `mkinney/solidcraft-machinability`; CamCraftLabs#319). The web page links it.

1. Get the release zip `machinability-<version>.zip`. Releases come from `mkinney/solidcraft-machinability` ([machinability-plugin-release.md](machinability-plugin-release.md), CamCraftLabs#222). Until the first release is published, the zip is the `machinability-plugin` artifact of the `machinability-plugin` CI workflow. You can also build it yourself (see **Build** below).
2. In SolidCraft, open **Preferences > Plugins**, choose **Install plugin…** and pick the zip.
3. The confirmation screen shows the summary ("Rates how easy the open design is to mill on a 3-axis mill: … Runs on your computer; no network access.") and lists what the plugin asks for:
   - **Files: the `file` command group** ("Read or write files within the approved folders"). The plugin uses it for one command: it exports the open design to STEP.
   - **A folder `work-folder-for-step-export`, read and write.** This is the plugin's work folder: it exports the open design to a STEP file here and rates it. Use **Browse…** to pick any empty folder of your own, for example `Documents/SolidCraft/machinability-work` in your home folder (SolidCraft cannot suggest one: **Install** stays off until a folder is chosen). Each rating writes `machinability-plugin.step` there, replacing the last one; a fix also writes `machinability-fixed.step` (the design after the fix, for the check). Each rated design also keeps its panel there, in `machinability-panel-<hash>.json`, where `<hash>` is 16 hex digits made from SolidCraft's id of the design (the list and what is open in it, so a click draws the panel again without rating again). The plugin keeps the ratings of the last 8 designs; when it drops an older one, it empties that design's panel file (a plugin cannot delete a file in SolidCraft 0.60.2), so you may see empty panel files there, and **Save the log to a file** writes `machinability-log.txt`. The plugin writes and reads no other file. Builds made before CamCraftLabs#307 called the folder `work`. SolidCraft keeps an approved folder only under the same name, so installing a newer build over one of those asks for the folder again.
   - **Use of 6 SolidCraft commands** (the list is below).
   - **Clock.** The plugin reads the time for its run log (the panel's **Log** tab).
   - **Entries and placement:** the entries by their ids. `rate` and `fix` read **Ribbon: Inspect**; the others read **Available by command**. The words "(unrecognized tabs appear under Plugins)" after the ribbon line are SolidCraft's, shown for every ribbon line: Inspect is a tab SolidCraft knows.
   - **Memory 512 MiB.** This is more than SolidCraft's default of 128 MiB, so the screen says how much the plugin asks for and what the default is. A rating needs more memory as the part gets more faces; CI measures the largest test parts at under half of this (see **Limits**). **Install** approves it for this exact package; an update asks again. Fuel stays at SolidCraft's default ceiling, 100,000,000,000.
4. Choose **Install**.

The plugin calls only six SolidCraft commands:

| Command | Why |
|---|---|
| `file.export_step` | Exports the open design to the work folder as STEP, the file it rates |
| `inspect.measure` | Reads the body names, to name the faces of a finding, and each body's volume, area and size, to tell whether the rating is still the design's (CamCraftLabs#310) |
| `model.faces` | Reads SolidCraft's face names, to match them to the STEP faces |
| `select.set` | Selects the faces of the finding you click |
| `solid.fillet` | Fix: rounds sharp inside corners; the only command that changes the design |
| `view.fit` | Frames the selected faces after a click on a row, keeping the view direction |

The entries, by id, with the name SolidCraft shows on their menu rows and dialogs (the ribbon buttons have the short labels **Rate** and **Fix corners**):

| Entry | Name | What it does |
|---|---|---|
| `rate` | Rate this design | Rates the open design and shows the panel (Inspect tab, Plugins menu) |
| `fix` | Fix sharp corners | Asks which sharp inside corners to round, then rounds them: every one, one finding, or all like one (Inspect tab, Plugins menu) |
| `show` | Show a finding | Panel only: selects and frames the faces of the clicked row; a rule row shows only its findings, a group row opens its places |
| `show-all` | Show all | Panel only: lists every rule's findings again |
| `log-save` | Save the log to a file | Panel only: writes the last runs to `machinability-log.txt` in the work folder |
| `settings` | Settings | Panel only: opens the rating settings |
| `fix-row` | Fix chosen | Panel only: rounds the corners of the chosen row: one place, a group, or the whole rule |
| `fix-like` | Fix all like chosen | Panel only: rounds every corner like the chosen row |
| `fix-all` | Fix all sharp corners | Panel only: rounds every sharp inside corner |
| `changed` | Is the machinability rating current? | Runs by itself after a design change and marks the rating out of date (a listener: no ribbon button; its Plugins menu row runs the same check) |

SolidCraft keeps the panel-only entries out of the Plugins menu; they stay commands for the panel, scripts and agents. Every other entry has a Plugins menu row, `changed` too: `"model_group": false` only keeps its button out of the Model tab's Plugins group (SolidCraft 0.60.2 `docs/plugins.md`, "Menu and ribbon entries").

## Use

- **Rate** in the **Machinability** group of the ribbon's **Inspect** tab (**Rate this design** in the Plugins menu) opens the settings dialog, then rates the open design. The **Machinability** panel docks on the right, tall enough for the list (CamCraftLabs#309), and shows, from the top:
  - **Rate again**, **Fix all sharp corners** and **Settings**, for the whole design.
  - **The status:** what the last action did or why it did nothing, in up to three short rows (for example "Rounded 72 corners with R4. Score 39 → 91. Undo to go back.", the issue's example). Errors are shown here too, not only in SolidCraft's message box.
  - **The rating:** score out of 100 and verdict, setups and material, and the part (bodies, size, face count).
  - **The Findings tab:** **Fix chosen**, **Fix all like chosen** and **Show all**, then the fix area for the chosen row, then the list. The list has one row per rule with its title, places and the points it takes off ("Sharp inside corner: 72 places, -<points> points"), most points first; under it one row per group of like findings with the page's severity words ("Cannot be made as designed: 72 places (…)"); under a group one row per place ("12. faces 10 and 13 at (18, 26, 2)"). A group of one place shows the place at once. A part with no finding shows "No problems found: this part is easy to make on a 3-axis mill."
  - **The Log tab:** the last 50 runs, newest first (see **Log**).
- **Click a row** to select its faces in the model and frame them. Faces behind others are hard to see: the status then says to set SolidCraft's **Visual Style** to **Wireframe** (a plugin cannot change the view style after its run; SolidCraft applies only a fit or home view). A click on a group opens its places (a second click closes it); a click on a rule shows only that rule's findings, until **Show all**. The fix area then says what **Fix chosen** does to that row, or, for a rule with no automatic fix, its suggested changes (the same as the web page's).
- **Rate again** rates the design again with the saved settings. **Settings** opens the dialog.
- **Another open design.** Each open design keeps its own rating. When you switch to another design, the status says "The panel shows the rating of another open design: press Rate again to rate this one." (or "This design is not rated yet: …"); clicking a row of a design rated before draws its own rating again.
- **After an edit**, the panel says "The design has changed since this rating: press Rate again." The plugin cannot rate on its own when the design changes (see **Limits**). It compares the shape of the bodies (each body's volume, area and size, from SolidCraft's `inspect.measure`) with the shape it rated, so a click on a finding, a rating or an undo and redo back to the same shape never marks the rating as old; a change that alters a body's volume, area or size does (CamCraftLabs#310). A move that changes none of them, such as moving one slot inside the plate, is not seen (see **Limits**).
- **When a run from the panel fails** (**Rate again**, **Fix chosen**, **Fix all like chosen**, **Fix all sharp corners**), the panel says so in plain words, with what to do (CamCraftLabs#315). After a failed rating the status reads "Not rated: the rating did not finish." with the problem and what to do under it, and the old rows are gone. After a failed fix, the rating stays and its status starts "Not fixed, the design is as it was." Two failures still show only SolidCraft's message, with the panel left as it was: a fix that fails after its fillet (for example "the changed part's volume grew by … nothing was changed"), which must fail so that SolidCraft rolls the design back; and a run that runs out of memory or fuel, which stops the plugin (the memory check before a rating refuses most of these in plain words, but not every one, and fuel is not checked). From the ribbon, the menu or a script, SolidCraft shows the error in its message box instead: SolidCraft keeps no panel change of a call that fails.

### Apply fix: round sharp inside corners

A MACH-SHARP-CORNER finding is an inside vertical corner sharper than your smallest tool (CamCraftLabs#264). The plugin can round it in the open design with SolidCraft's own fillet, as a fillet step of the design:

- In the panel, **click a row** of the sharp corners, then choose **Fix chosen**: a place rounds that corner, a group every corner of the group, the rule row every sharp corner. **Fix all like chosen** rounds every corner of the chosen place's group (the group's own places, as its row counts them). A list saved by an older plugin has no place numbers: its group fix rounds every finding with the same rule, measured value and limit, which may be more, and the fix area says so; **Rate again** makes a new list. When the panel's saved list cannot be read, the fix buttons change nothing and the status says to press **Rate again**. **Fix all sharp corners**, at the top of the panel, needs no click. A row of another rule has no automatic fix: the fix area shows its suggested changes and the fix buttons change nothing.
- **Fix corners** (Inspect tab; **Fix sharp corners** in the Plugins menu and as a tool for agents) asks first, in a dialog: **Only finding number** (0 = every one), **Every finding like number** (0 = off) and **Radius** (0 = the default).
- **The radius** is 1.3 times the smallest tool radius of the settings (3.9 mm with the 3 mm default), the rule's own advice; the dialog takes any radius above 0 and at most 100 mm. Why 1.3 times: [decisions/264-apply-fix.md](decisions/264-apply-fix.md), item 1.
- **All or none.** Before it changes anything, the plugin checks that each chosen corner's walls are wide enough for the radius: a fillet of radius R takes R of each wall, so a flat wall with a chosen corner at each end must be at least 2 R wide. When a corner does not fit, or when SolidCraft's fillet refuses the corners, the fix rounds none of them. The panel's status line then names each corner that stopped it (finding number and position) and why, and the reply has the same with `applied: false`. When SolidCraft's message does not name the corner, the status line says so; round the corners one at a time with **Fix chosen** to find it.
- **Checked before it stays.** The plugin runs one `solid.fillet` on the corner edges, exports the changed design, rates it again, and keeps the change only when every chosen corner is gone and the volume grew by the fillets. Otherwise the fix fails with a message and SolidCraft takes the whole call back, so the design is as it was. (This message is in SolidCraft's message box and the Messages log, not in the panel: SolidCraft drops the panel changes of a call that fails.)
- **The result.** The panel shows the new rating, and its status says how many corners were rounded, with what radius, and the score before and after ("Rounded 4 corners with R3.9. Score <before> → <after>. Undo to go back."), and any new finding. The reply has how many findings are gone, still there and new, with the lists and `sharp_corners_left`. The panel's rating is now the fixed design, so you can click another finding and fix again without **Rate again**.
- **Undo.** A fix is one step: one **Undo** takes it back. Save the design to keep it, and use SolidCraft's STEP export for the changed STEP.
- **One body.** The fix takes a design with one body; rate and fix a design with several bodies one body at a time, or use the CLI (`machinability fix`).

### Settings

These are the same settings, lists and defaults as the CLI and the web page (the shared `machinability` library, CamCraftLabs#261, #276, #289): with no settings changed the plugin gives the CLI's `analyze` result for the same part, which CI checks on the demo part and the slot plate (`plugin_ci.py parity`).

| Setting | Default | Meaning |
|---|---|---|
| material | aluminum-6061 | Material of the part, by name from the shared list; it sets the material factor of the score |
| coolant | As the machine | Coolant: as the picked machine says (flood when it does not), or flood, mist, air or dry |
| directions | Top only (+Z) | Directions a setup may face: top only, six sides (±X, ±Y, ±Z), or six sides and the 45 degree directions (3+2) |
| tool_min_radius | 3 mm | Smallest end mill radius you have (0 < r ≤ 100 mm) |
| stock | No limit | Stock size: **No limit**, or **Enter the stock size** for the X, Y and Z fields |
| travel (Machine) | No limit | Machine travel: **No limit**, a machine from the shared list (its travel and coolant), or **Enter the travel** for the X, Y and Z fields |
| verbose (Debug) | off | Writes each run's memory use to SolidCraft's plugin log (the Log tab has it always) |

The plugin keeps the settings for the next rating.

### Log

The panel's **Log** tab lists the last 50 runs of **Rate**, the fixes and their buttons, newest first: the time (UTC), the entry, the bodies, the faces, the memory used of the limit, the seconds taken and the result or the error in plain words. **Save the log to a file** writes them, oldest first, to `machinability-log.txt` in the work folder, to attach to a bug report (SolidCraft gives a plugin no clipboard). A run that SolidCraft stops (out of memory or fuel, or cancelled) leaves no line: SolidCraft keeps a run's settings and files only when it ends well. A run that worked but whose line could not be stored stands as it is (a fix is not taken back); only SolidCraft's plugin log then has a line ("the … run worked but is not in the panel's Log tab"), not the panel's Log tab.

## Limits

- **The STEP file must be 1 MiB or smaller.** SolidCraft lets a plugin read at most 1 MiB of a file. A larger design gives SolidCraft's read error. To rate it, export it to STEP and use the CLI or the web page.
- **Time and memory.** A rating is a SolidCraft job, so it may run up to ten minutes. Each rating writes the memory it used to the reply's `usage` and the panel's Log tab, and, with the **Debug** setting, to the plugin log (`machinability: N faces, usage {...}`). The CI workflow prints that and the time of each test part. In CI the 500-face test part (`many_faces`) peaked at 48.5 MiB and took about 9 s, the demo part (56 faces) 45.5 MiB and about 1 s, and slot_plate (78 faces) 18.1 MiB, all below half the 512 MiB request and inside the 30 s limit. CI fails when a rating passes half the request. SolidCraft 0.60.2 does not let this plugin read its fuel.
- **No re-rating on change.** SolidCraft runs a `design.changed` listener as read-only, with a small fuel and time budget. A listener cannot export STEP, so it cannot rate. It only marks the panel as out of date, after one read-only `inspect.measure` when the design's token is not the rated one.
- **The shape, not the token.** SolidCraft gives the design a new token on every committed edit call, and the plugin's own **Rate** and row click are edit calls, so the token cannot tell a click from a change. Two designs with the same bodies, volumes, areas and sizes to 0.0001 count as the same shape.
- **Faces are matched, not passed through.** The plugin reads the STEP file, so it matches its faces to SolidCraft's by kind, area, normal, radius and position. A face with no match is still listed in the row by its STEP face number, but a click cannot select it.
- **Surfaces.** Planes and cylinders are exact. Other surfaces are meshed numerically, as on the web page.
- **One rating at a time.** The STEP file in the work folder is replaced on each rating.

## Troubleshooting

| Message | What to do |
|---|---|
| permission denied (`file` group or `work-folder-for-step-export` folder) | Install again and approve the `file` group and a folder for `work-folder-for-step-export`. |
| the design has no body to rate | The design is empty or holds only sketches. |
| material 'x': use one of … | Pick a material from the list. |
| stock: give X, Y and Z above 0 and at most 100000 mm, or all three 0 for none | Give all three sizes, or set all to 0 (machine travel likewise). |
| the design has changed since it was rated; rate it again | A body was removed after the rating; press **Rate again**. |
| click a sharp corner in the panel's findings first | **Fix chosen** and **Fix all like chosen** act on the row you clicked last. |
| No automatic fix for the chosen finding … | The chosen row is of another rule; its suggested changes are in the fix area above the list. Nothing was changed. |
| the design has changed since it was rated; press Rate again and click the corner | The geometry changed after the rating (an edit, or an undo of a fix); finding numbers may have changed. The fix button changed nothing; this line is in the panel's status, and the reply has `applied: false`. |
| Rounded none of the N corner(s) with R…: finding n at (x, y, z): its wall is … mm wide and … need … mm | The radius does not fit that corner; use a smaller radius, or fix the other corners one at a time. The design is as it was. |
| Rounded none of the N corner(s) with R…: … SolidCraft's fillet said: … | SolidCraft's fillet refused the corners together; the design is as it was. |
| the part has no MACH-SHARP-CORNER finding to fix | Nothing to round. |
| after the fix the check still finds sharp corners … nothing was changed | SolidCraft's fillet did not remove the corner (for example, a radius too small for the tool); the design is as it was. |
| the changed part's volume grew by … nothing was changed | The fillet did not add the material it should; the design is as it was. |
| the fix takes a design with one body | See **Apply fix**. |
| SolidCraft found none of this finding's faces; its row names them instead | No face of that finding was matched, so read the faces in the row. |
| this design is too large for the plugin's memory: rating it needs about N MiB … | The plugin estimates the memory before it rates, and the design does not fit. Export it to a STEP file and rate it with the command-line tool or the web page. |
| Machinability … needed more than the N MiB of memory allowed (SolidCraft's message) | The plugin was installed without approving its memory request, or SolidCraft's ceiling is lower. Install the plugin again and approve the memory, or raise **Max plugin memory (MiB)** in **Preferences > Plugins**. |

## Build

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-tools --version 1.243.0 --locked
crates/machinability-plugin/package.sh target/machinability-plugin/machinability
solidcraft-cli plugin check target/machinability-plugin/machinability
solidcraft-cli plugin test target/machinability-plugin/machinability --require-cases
python3 crates/machinability-plugin/ci/plugin_ci.py zip target/machinability-plugin/machinability target/machinability-plugin/dist
```

`package.sh` builds the component, `plugin.json` and the plugin's own test cases. The CI workflow `.github/workflows/machinability-plugin.yml` also adds one case per test part of `data/machinability/expected.json`, whose expected reply is the CLI's result on the same SolidCraft design, and one case per memory part (`tools/solidcraft-parts/machinability_demo.json`, the demo part of CamCraftLabs#267, and `many_faces.json`, about 500 faces). It runs every case through SolidCraft headless and fails when a rating's memory passes half of the manifest's request (`plugin_ci.py usage`). It then installs the release zip into a scratch plugins folder, approving the memory request as **Install** does, and rates a design with it. Last, `plugin_ci.py sequences` clicks through the panel with the installed zip: each file of `crates/machinability-plugin/sequence-tests/` is several entries and commands (rate, a row click, a fix, Undo, `inspect.measure`) on one open design in one SolidCraft session, because a `plugin test` case is one call on a fresh design.
