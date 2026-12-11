# machinability plugin for SolidCraft

A SolidCraft plugin that rates the open design the way the [machinability tool](machinability.md) does. It gives the same score, verdict, setups, deductions and findings as the CLI, the MCP server and the web page (CamCraftLabs#220). It runs inside SolidCraft, with no AI and no network. Its design decisions are in [decisions/220-machinability-plugin.md](decisions/220-machinability-plugin.md).

## Install

You need SolidCraft 0.60.2 or newer (desktop).

1. Get the release zip `machinability-<version>.zip`. Releases come from `mkinney/solidcraft-machinability` ([machinability-plugin-release.md](machinability-plugin-release.md), CamCraftLabs#222). Until the first release is published, the zip is the `machinability-plugin` artifact of the `machinability-plugin` CI workflow. You can also build it yourself (see **Build** below).
2. In SolidCraft, open **Preferences > Plugins**, choose **Install plugin…** and pick the zip.
3. The confirmation screen shows the summary ("Rates how easy the open design is to mill on a 3-axis mill: … Runs on your computer; no network access.") and lists what the plugin asks for:
   - **Files: the `file` command group** ("Read or write files within the approved folders"). The plugin uses it for one command: it exports the open design to STEP.
   - **A folder `work-folder-for-step-export`, read and write.** This is the plugin's work folder: it exports the open design to a STEP file here and rates it. Use **Browse…** to pick any empty folder of your own, for example `Documents/SolidCraft/machinability-work` in your home folder (SolidCraft cannot suggest one: **Install** stays off until a folder is chosen). Each rating writes `machinability-plugin.step` there, replacing the last one; a fix also writes `machinability-fixed.step` (the design after the fix, for the check). The plugin writes and reads no other file. Builds made before CamCraftLabs#307 called the folder `work`. SolidCraft keeps an approved folder only under the same name, so installing a newer build over one of those asks for the folder again.
   - **Use of 11 SolidCraft commands** (the list is below).
   - **Entries and placement:** the entries by their ids. `rate` and `fix` read **Ribbon: Inspect**; the others read **Available by command**. The words "(unrecognized tabs appear under Plugins)" after the ribbon line are SolidCraft's, shown for every ribbon line: Inspect is a tab SolidCraft knows.
   - **Memory 512 MiB.** This is more than SolidCraft's default of 128 MiB, so the screen says how much the plugin asks for and what the default is. A rating needs more memory as the part gets more faces; CI measures the largest test parts at under half of this (see **Limits**). **Install** approves it for this exact package; an update asks again. Fuel stays at SolidCraft's default ceiling, 100,000,000,000.
4. Choose **Install**.

The plugin calls only these eleven SolidCraft commands. Only the Apply fix entries change the design, each with one of the five commands marked "Fix", as one undo step. None of the eleven is in a command group except `file.export_step`, so `file` stays the only group the plugin asks for:

| Command | Why |
|---|---|
| `file.export_step` | Exports the open design to the work folder as STEP, the file it rates |
| `inspect.measure` | Reads the body names, to name the faces of a finding, and each body's volume, area and size, to tell whether the rating is still the design's (CamCraftLabs#310) |
| `model.faces` | Reads SolidCraft's face names, to match them to the STEP faces |
| `select.set` | Selects the faces of the finding you click |
| `solid.fillet` | Fix: rounds sharp inside corners |
| `solid.cone` | Fix: cuts a 118 degree drill point at the floor of a flat-bottom hole |
| `solid.cylinder` | Fix: cuts a hole's floor away (through hole) or fills its bottom (shorter hole) |
| `solid.offset_face` | Fix: moves a hole's wall to the nearest common drill size |
| `inspect.face_kernel_info` | Reads which feature made a small radius, to grow it there |
| `timeline.inspect` | Reads that feature's type and fields: only a Fillet feature is changed |
| `timeline.edit` | Fix: sets the Fillet feature's radius to the tool radius |

The entries, by id, with the name SolidCraft shows on their buttons, menu rows and dialogs:

| Entry | Name | What it does |
|---|---|---|
| `rate` | Rate this design | Rates the open design and shows the panel (Inspect tab, Plugins menu) |
| `fix` | Fix sharp corners | Rounds sharp inside corners: every one, one finding, or all like one (Inspect tab, Plugins menu) |
| `show` | Show a finding | Panel only: selects the faces of the clicked finding |
| `settings` | Settings | Panel only: opens the rating settings |
| `fix-row` | Fix this corner | Panel only: rounds the corner of the chosen row |
| `fix-like` | Fix all like this | Panel only: rounds every corner like the chosen row |
| `fix-all` | Fix all sharp corners | Panel only: rounds every sharp inside corner |
| `fix-finding` | Fix a hole or a small radius | Fixes one hole or small-radius finding: an action and the finding's number or a point near it (Plugins menu, a tool for agents) |
| `fix-drill-point` | Drill-point bottom (118 deg) | Panel only: gives the chosen flat-bottom hole a 118 degree drill point |
| `fix-through` | Make it a through hole | Panel only: cuts the chosen hole's floor away when it is within 3 mm of the other side |
| `fix-shorten` | Shorten the hole | Panel only: makes the chosen deep hole as deep as the rule's limit |
| `fix-smaller-drill` | Smaller common drill | Panel only: makes the chosen hole the next smaller common drill size |
| `fix-larger-drill` | Larger common drill | Panel only: makes the chosen hole the next larger common drill size |
| `fix-grow-radius` | Grow the radius to the tool | Panel only: grows the chosen small radius to the tool radius in its Fillet feature |
| `changed` | Is the machinability rating current? | Runs by itself after a design change and marks the rating out of date (a listener: no ribbon button; its Plugins menu row runs the same check) |

SolidCraft keeps the panel-only entries out of the Plugins menu; they stay commands for the panel, scripts and agents. Every other entry has a Plugins menu row, `changed` too: `"model_group": false` only keeps its button out of the Model tab's Plugins group (SolidCraft 0.60.2 `docs/plugins.md`, "Menu and ribbon entries").

## Use

- **Rate this design** in the **Machinability** group of the ribbon's **Inspect** tab (also in the Plugins menu) opens the settings dialog, then rates the open design. The **Machinability** panel docks on the right and shows:
  - **Summary:** score out of 100, setups, material, part (bodies, size and face count), and status.
  - **Deductions from 100:** each rule with its count and the points it takes off.
  - **Findings:** severity, rule, what was found, and the faces.
- **Click a finding** to select its faces in the model. The row also names the faces: by SolidCraft's face name when the face has one (with the body name first when the design has more than one body), else `<body> face <index>` with SolidCraft's face index. `face <n>` (no body) is a face SolidCraft's list did not match, numbered as in the exported STEP.
- **Rate again** (in the panel) rates the design again with the saved settings. **Settings** opens the dialog.
- **After an edit**, the panel says "The design has changed since this rating: press Rate again." The plugin cannot rate on its own when the design changes (see **Limits**). It compares the shape of the bodies (each body's volume, area and size, from SolidCraft's `inspect.measure`) with the shape it rated, so a click on a finding, a rating or an undo and redo back to the same shape never marks the rating as old; a change that alters a body's volume, area or size does (CamCraftLabs#310). A move that changes none of them, such as moving one slot inside the plate, is not seen (see **Limits**).
- **When a run from the panel fails** (**Rate again**, **Fix this corner**, **Fix all like this**, **Fix all sharp corners**), the panel says so in plain words, with what to do (CamCraftLabs#315). After a failed rating the summary reads **Score: Not rated**, **Problem** and **What to do**, and the old rows are gone. After a failed fix, the rating stays and its status starts "Not fixed, the design is as it was." Two failures still show only SolidCraft's message, with the panel left as it was: a fix that fails after its fillet (for example "the changed part's volume grew by … nothing was changed"), which must fail so that SolidCraft rolls the design back; and a run that runs out of memory or fuel, which stops the plugin (the memory check before a rating refuses most of these in plain words, but not every one, and fuel is not checked). From the ribbon, the menu or a script, SolidCraft shows the error in its message box instead: SolidCraft keeps no panel change of a call that fails.

### Apply fix: round sharp inside corners

A MACH-SHARP-CORNER finding is an inside vertical corner sharper than your smallest tool (CamCraftLabs#264). The plugin can round it in the open design with SolidCraft's own fillet, as a fillet step of the design:

- In the panel, **click a sharp corner** in the findings, then choose **Fix this corner**, or **Fix all like this** (every finding with the same rule, measured value and limit). **Fix all sharp corners** needs no click.
- **Fix sharp corners** (Inspect tab, also in the Plugins menu and as a tool for agents) opens a dialog: **Only finding number** (0 = every one), **Every finding like number** (0 = off) and **Radius** (0 = the default).
- **The radius** is 1.3 times the smallest tool radius of the settings (1.3 mm with the 1 mm default), the rule's own advice; the dialog takes any radius above 0 and at most 100 mm. Why 1.3 times: [decisions/264-apply-fix.md](decisions/264-apply-fix.md), item 1.
- **All or none.** Before it changes anything, the plugin checks that each chosen corner's walls are wide enough for the radius: a fillet of radius R takes R of each wall, so a flat wall with a chosen corner at each end must be at least 2 R wide. When a corner does not fit, or when SolidCraft's fillet refuses the corners, the fix rounds none of them. The panel's status line then names each corner that stopped it (finding number and position) and why, and the reply has the same with `applied: false`. When SolidCraft's message does not name the corner, the status line says so; round the corners one at a time with **Fix this corner** to find it.
- **Checked before it stays.** The plugin runs one `solid.fillet` on the corner edges, exports the changed design, rates it again, and keeps the change only when every chosen corner is gone and the volume grew by the fillets. Otherwise the fix fails with a message and SolidCraft takes the whole call back, so the design is as it was. (This message is in SolidCraft's message box and the Messages log, not in the panel: SolidCraft drops the panel changes of a call that fails.)
- **The result.** The panel shows the new rating, and its status says how many corners were rounded and how many findings are gone, still there and new. The reply has the same, with the lists and `sharp_corners_left`. The panel's rating is now the fixed design, so you can click another finding and fix again without **Rate again**.
- **Undo.** A fix is one step: one **Undo** takes it back. Save the design to keep it, and use SolidCraft's STEP export for the changed STEP.
- **One body.** The fix takes a design with one body; rate and fix a design with several bodies one body at a time, or use the CLI (`machinability fix`).

### Apply fix: holes and small radii

More findings have an automatic fix (CamCraftLabs#312). Each is one ordinary SolidCraft edit, made on the row you clicked last, and each button fixes only rows of its own rule:

| Rule | Button | What it does |
|---|---|---|
| MACH-HOLE-FLAT-BOTTOM | Drill-point bottom (118 deg) | Cuts a cone of the hole's diameter and a 118 degree point at the floor (`solid.cone`), so a drill makes the hole in one pass. Refused when the point would break through. |
| MACH-HOLE-FLAT-BOTTOM, MACH-HOLE-DEEP | Make it a through hole | Cuts the floor away (`solid.cylinder`, the hole's diameter) when it is at most 3 mm from the other side ("a few mm" in the issue); else refused with the distance. A deep hole made through is still deep: drill it from both sides. |
| MACH-HOLE-DEEP | Shorten the hole | Fills the bottom of a flat-bottom hole (`solid.cylinder`, join) so that it is as deep as the rule's limit, 3 x D by default (0.01 mm less, so the check after does not find it again). |
| MACH-HOLE-SIZE | Smaller common drill, Larger common drill | Moves the hole's wall (`solid.offset_face`) to the nearest common drill size below or above, of the same series as the rule (0.1 mm steps to 3 mm, 0.5 mm steps to 32 mm, 1/64 inch steps). A hole with a drill-point bottom is refused: change it in the feature that made it. |
| MACH-SMALL-RADIUS | Grow the radius to the tool | Sets the radius of the Fillet feature that made it to the smallest tool radius of the settings (`timeline.edit`). Every edge of that Fillet feature grows with it. Refused, with the feature named, when the radius was made by another feature (a sketch arc, a cut) or SolidCraft does not say which feature made it (a body imported from STEP); then change the radius where it was made. |

- **Which fix applies.** A click on a row puts in the status line what each fix of its rule would do on that finding (with the sizes), or why it cannot. For a rule with no automatic fix (MACH-THIN-WALL, MACH-UNDERCUT, MACH-TRAVEL and the others) the status line gives the rule's suggested changes as text.
- **Refused.** A button pressed on a row of another rule, or a fix that cannot be done there, changes nothing; the status line says why ("… not applied: … The design is as it was."), and the reply has `applied: false` and `why`.
- **Checked before it stays.** After the command the plugin exports the design, rates it again and keeps the change only when the finding is gone and the volume changed by the fix's own amount (a grown radius: at least its own arcs' and at most every arc of that radius). Else the call fails and SolidCraft takes it back.
- **Undo.** One **Undo** takes a fix back. The panel then shows the new rating, as after a corner fix.
- **Agents and scripts** use `fix-finding` with `action` (`drill-point`, `through`, `shorten`, `smaller-drill`, `larger-drill`, `grow-radius`) and `finding` (its number in the rating) or `near` ([x, y, z] in mm: the finding of the action's rules nearest that point, within 10 mm; for a hole, its axis). The reply of `rate` lists in `fixes` what each fix would do on each finding.

### Settings

These are the same settings as the web page. 0 means no limit.

| Setting | Default | Meaning |
|---|---|---|
| material | aluminum-6061 | Material of the part; it sets the material factor of the score |
| directions | 6 | Directions a setup may face: six sides (±X, ±Y, ±Z), top only (+Z), or six sides and the 45 degree directions (3+2) |
| tool_min_radius | 1 mm | Smallest end mill radius you have (0 < r ≤ 100 mm) |
| stock_x/y/z | 0 | Stock size. Give all three or none |
| travel_x/y/z | 0 | Machine travel. Give all three or none |

The plugin keeps the settings for the next rating.

## Limits

- **The STEP file must be 1 MiB or smaller.** SolidCraft lets a plugin read at most 1 MiB of a file. A larger design gives SolidCraft's read error. To rate it, export it to STEP and use the CLI or the web page.
- **Time and memory.** A rating is a SolidCraft job, so it may run up to ten minutes. Each rating writes the memory it used to the plugin log (`machinability: N faces, usage {...}`) and to the reply's `usage`. The CI workflow prints that and the time of each test part. In CI the 500-face test part (`many_faces`) peaked at 48.5 MiB and took about 9 s, the demo part (56 faces) 45.5 MiB and about 1 s, and slot_plate (78 faces) 18.1 MiB, all below half the 512 MiB request and inside the 30 s limit. CI fails when a rating passes half the request. SolidCraft 0.60.2 does not let this plugin read its fuel.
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
| click a sharp corner in the panel's findings first | **Fix this corner** and **Fix all like this** act on the finding you clicked last. |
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
