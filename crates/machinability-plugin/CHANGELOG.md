# Changelog

What changed for users of the machinability SolidCraft plugin. Each release's section is also the
section of `CHANGELOG.md` in `mkinney/solidcraft-machinability`, which the release workflow
publishes as the release notes. An entry that waits for a release is a file in `changelog.d/`
(`docs/layout.md`); nobody adds one under [Unreleased].

## [Unreleased]

## [0.6.0] - 2026-12-24

- New: the button **Show jaws** at the top of the panel. It draws vise jaws round the part, so you can see where they sit and what they cover. The button takes the first way to hold that names jaws: plain jaws, step jaws, or V jaws for round stock. A script or an agent can choose the setup and the kind with `machinability.show-jaws`. The jaws are two grey, half transparent bodies whose names begin with `Fixture: `, with a space after the colon. The status line gives the faces they cover and the size of the grip. A second press replaces them. Each press is one step for **Undo** (CamCraftLabs#1085).
- The drawn jaws are an aid to look at, not a check of the setup. The plugin only checks that they do not cut into the finished part, that they fit the faces or the round stock they close on, and that plain and step jaws touch at least 3 mm of its height. It does not check the raw stock, the vise under the jaws, the tool and its holder, the clamping force, or whether the part bends, slips or tips.
- The jaws always have the size of one set of 4 in jaws: 101.6 mm wide and 44.45 mm high. **Vise width** in the settings changes how far they may open, not their size.
- **Show jaws** uses the plugin settings, not the intent kept in the design (**Edit intent**). The rating uses the intent. So with an intent in the design, the jaws can belong to a setup that the panel does not list, or the button can refuse although the panel names jaws (CamCraftLabs#1273).
- When no jaws can be drawn, the button stops with an error that says why, for example that the part is not round stock or that the jaws would cut into it. The panel does not show the reason (CamCraftLabs#1273). The design stays as it was.
- The rating leaves out every body whose name begins with `Fixture: `, with the space, also your own. A body named `Fixture:plate` is rated as part of the design. **Show jaws** takes away only the jaws that it drew.
- Undo the jaws before you use a fix, Moldability or Make Parametric. The fixes refuse a design with the jaws in it (CamCraftLabs#1250). Moldability 0.3.8 and Make Parametric 0.2.0 still count the jaws as part of the design.
- Better advice on how to hold the part: it no longer offers a vise on two faces that do not lie opposite each other. When a setup was held only by such a pair, the finding that nothing can hold it (MACH-HOLD) can now appear, and the score can go down (CamCraftLabs#1201).
- A thin plate with crossed ribs is now held by its sides, not by the tips of the ribs. On some other parts the advice and the setups finding also name another pair of faces than before (CamCraftLabs#1202).
- The advice now also says to check that the part cannot tip when a tall plate is clamped on a narrow foot, and when the jaws touch only one small boss of a tall part (CamCraftLabs#1202).
- The advice still says what to try and what to check. It is no promise that the part will hold.
- Known limits: **Show jaws** ignores the intent kept in the design (CamCraftLabs#1273), a part that lies at an angle can get a false MACH-HOLD (CamCraftLabs#1212), the setups finding can say that nothing holds a setup while the advice offers the raw stock (CamCraftLabs#1264), a suggested vise grip can touch only a small part of the faces (CamCraftLabs#1262), a narrow pocket that is turned in its plate can be missed (CamCraftLabs#1253), and with a `Fixture: ` body of your own before the part, a click on a finding can select a wrong face (CamCraftLabs#1250).
- The update asks for your approval again, because **Show jaws** uses six more SolidCraft commands: `file.export`, `solid.box`, `solid.combine`, `solid.move`, `solid.remove` and `appearance.assign`. The oldest SolidCraft version it runs on is still 0.60.2.

## [0.5.0] - 2026-12-24

- New: for each setup, the ways to hold the part and why. After a rating, the panel shows up to three ways for each setup, the best one first: for example a vise, step jaws, V jaws, a chuck or collet, tape or a vacuum table, clamps on a plate, or soft jaws. Each way gives the reason from your part and one thing to watch. A setup with no good way says what is missing, for example how far a vise must open. Scroll the rating rows at the top of the panel to see it. The exported report has it too, under **How to hold** (CamCraftLabs#1084).
- The advice says what to try and what to check. It is no promise that the part will hold. It does not change the score.
- Known limits of the advice: it can offer a vise on two faces that do not lie opposite each other (CamCraftLabs#1201), and for a few shapes, such as a thin plate with crossed ribs or a tall plate on its end, it can choose a poor grip or not warn that the part can tip (CamCraftLabs#1202).
- New setting: **Vise width** in the rating dialog. The advice offers a vise only when the two gripped faces are no farther apart than this. It starts at 101.6 mm (4 in); a 6 in vise is 152.4 mm (CamCraftLabs#1084).
- The vise faces named in the setups finding are chosen better. For example, a plate that stands on its end is held by its sides, not by the top of a small boss (CamCraftLabs#1084).
- The face that a part sits on is now measured along its own edges, not along the axes of the design. For a part that lies at an angle, the finding that nothing can hold it (MACH-HOLD) can therefore appear or go away, and the score can change a lot. A part at an angle can still get another answer than the same part lying straight, so lay the part along the axes before you rate it (CamCraftLabs#1084).
- A punched hole in sheet metal must now be at least twice as wide as the sheet is thick when the material is alloy steel 4140 or stainless steel. A smaller hole is a costly finding, so the score of such a part can go down. Other sheet materials keep the limit of one thickness (CamCraftLabs#589).
- The advice for a finishing pass no longer asks for a higher cutting speed, because no source we read gives one. It asks for one extra cut with a sharp tool and a slower feed (CamCraftLabs#589).
- On some parts with freeform faces, the area or the share of a face that the tool cannot reach changes a little, because of a change in how these faces are read. On our test parts, no score changed by this (CamCraftLabs#1081).
- The update needs no new SolidCraft permission, and the oldest SolidCraft version it runs on is still 0.60.2.

## [0.4.2] - 2026-12-21

- A part with a drill point whose cone ends in its tip is now read. Before, it was refused with "a boundary point is not on its surface" (CamCraftLabs#668).
- The update needs no new SolidCraft permission.

## [0.4.1] - 2026-12-21

- A design with more than 200,000 mesh triangles is refused as soon as the reader passes that number. Before, every face was meshed first, which could use up the plugin's memory and stop it with SolidCraft's own message (CamCraftLabs#760).
- The book pages cited by six rules (bored holes, crossing holes, small holes, slot depth, sheet-metal features and sheet bends) have been read and checked, so their findings no longer count as unverified. No limit changed; some notes on finishing methods and aluminium ratings are worded more exactly (CamCraftLabs#589).
- The update needs no new SolidCraft permission.

## [0.4.0] - 2026-12-19

- New check: a counterbore that does not fit its cap screw (MACH-CBORE, a note). The clearance hole names the socket head cap screw, metric or inch (1960 series); the counterbore should then be that screw's counterbore diameter (within 0.25 mm) and at least as deep as its head. The note names the nearest screw. A stepped bore whose smaller hole fits no screw, such as a bearing seat, gives no finding. A counterbore of the right size, and its clearance hole, are no longer "not a common drill size" (CamCraftLabs#640).
- New check: a steel part that is hardened after machining (MACH-HARDEN). Turn on **Hardened after machining** in the rating dialog, or set it in the design's machining intent. Sharp inside edges (floor edges too) and a thin section beside a thick one are costly, because the part can crack or warp in the quench; blind holes are a note. Each finding has its own fix. Curved inside edges are not checked. The setting is off at first and does nothing for a material that is not a steel (CamCraftLabs#617).
- New check: a hole that crosses another hole, breaks into a pocket or a step at its side, or starts or ends on a curved face (MACH-HOLE-CROSS, costly). The finding says whether the point of the drill stays in solid material and, for two holes, which one to drill first when the order matters.
- New check: a thread too short to hold (MACH-THREAD-ENGAGE, costly). It compares the thread with the length a steel screw needs in the material: 1.5 x the diameter in steel, stainless steel, cast iron, titanium and nickel alloys, and 1.5 x the diameter + 1.6 mm in aluminium and copper alloys. A tapped hole with no depth given is compared with the longest thread the hole allows. Pipe threads, plastics, wood and composites are not checked.
- New: bent sheet parts get their bend radius checked (MACH-SHEET-BEND). Pick one of the two new sheet materials, **Low-carbon steel sheet (half-hard)** or **Aluminium 1050-H14 sheet**: a bend tighter than the sheet takes is a costly finding with the least radius, and a bend with no inside radius cannot be made. With any other material the sheet finding says that the bend radius is not checked.
- New check: a hole under 3 mm is a note, because small drills break easily. It is costly when the hole is also deeper than 3 x its diameter, or the material is stainless steel, titanium or a nickel alloy. With a smallest tool under 3 mm across, the limit is that tool's diameter.
- Bored holes: nonstandard diameters and diameters above 32 mm are checked for boring reach (5 x D) and blind chip room (D / 4, a note when the method is unknown because circular milling differs). Common drills keep the drilling rule. Source pages from #638 remain marked unverified.

## [0.3.0] - 2026-12-18

- New: machine limits from the machine's operator manual. In the rating dialog, machines whose travel is taken from a manual page come first ("limits from the operator manual"; today the Tormach 770MX). With one picked, its travel is checked, MACH-TRAVEL and MACH-NEAR-TRAVEL name the manual page, and a new note, MACH-SPINDLE-SPEED, says when the smallest tool needs more rpm than the spindle's top speed (CamCraftLabs#594). Without a picked machine the rating is unchanged.
- Check full-width slot depth against the material limit (`MACH-SLOT-DEPTH`, CamCraftLabs#639); mark the floor and both walls, with design and process suggestions.
- New check: a hole too near a side face or another hole (MACH-HOLE-EDGE). A web under the smallest wall (1 mm unless you change it) is costly. A hole centre under 1.5 x its diameter from a side face is a note: the edge can tear if a screw or pin carries load there. The finding names the hole, the web and the face or the second hole. The book pages behind the rule are not checked yet, and the finding says so.
- New: a bent sheet-metal part is checked for features that punch or bend badly: a hole smaller than the sheet is thick, holes too close to each other, to an edge or to a bend, narrow tabs, and (a note) sharp corners of the blank. Each finding gives the distance, the limit and the fixes for that problem.
- New: tapped holes from the geometry. A rating groups the tap drill holes by thread and proposes them, for example "Tapped holes: looks like a tap drill for M5 x 0.8 (3 holes)"; a proposal costs no points. **Confirm threads** in the panel keeps the proposals in the design (one undo step) and rates again: each confirmed hole is then checked as a thread, 2 x its diameter deep, and a blind hole must leave room below the thread for the tap (for 1/4-20, 10.2 mm with a plug tap, 5.8 mm with a bottoming tap). The finding names the deepest full thread the hole allows with each tap. A hole whose face is named for a thread ("M6x1") is checked as that thread without a question.
- Fixed: a tap drill hole was "not a common drill size". Metric tap drills (for example D3.3 for M4, D4.2 for M5, D6.7 for M8, D10.2 for M12), number drills and letter drills are now common drill sizes, and a hole finding names the thread, for example "hole D4.20 (tap drill for M5 x 0.8)". The fix "change to the nearest common drill size" can now also offer these drills.
- The panel's title is "Rating results", not "Machinability" again. SolidCraft's header already shows the plugin's name before the title, and the title no longer repeats the plugin name. Whether the desktop app now shows each header once is not yet checked.

## [0.2.3] - 2026-12-16

- Two more fixes, each one undoable edit. **Chamfer instead of the round** makes a round outside edge (an edge break) a 45 degree chamfer of the same width, so a 90 degree chamfer mill cuts it in one pass: the plugin turns the Fillet feature that made the round into a Chamfer feature. **Widen to a common cutter** moves the walls of a deep narrow slot back until it is as wide as the smallest common end mill that reaches its depth within 4 times its diameter. Each is checked by rating the design again: the finding must be gone, or nothing changes. A fix that cannot be done says why, for example "no room to widen: the wall behind face 9 is 1.50 mm thick".
- The update asks for your approval again: the chamfer fix uses one more SolidCraft command, `timeline.redefine`.
- The plugin's page in the SolidCraft Workshop shows a cover and three more pictures of the plugin at work: the score and the findings, a fix applied, and a clean part.
- Fixed: long rows of the panel's findings list ended in "..." and could lose the points. A long text now goes on in the next row.
- After an update of the plugin with SolidCraft left open, the panel's status says "Plugin updated: restart SolidCraft to finish the update if "could not refresh" still shows above." SolidCraft keeps the old version's "The plugin could not refresh after the design changed" banner until the design changes or SolidCraft restarts, also after **Rate**, and a plugin cannot clear it. The line goes at the next design change. The reply of `rate` has it in `update_note`.
- Chamfers are their own check, MACH-EDGE-CHAMFER, apart from edge rounds (MACH-EDGE-ROUND). A chamfer that a stock chamfer tool cuts (60, 82, 90, 100 or 120 degrees included; a 45 degree chamfer is a 90 degree tool) is no longer a finding: the panel names the tool under the score, for example "MACH-EDGE-CHAMFER: 90 deg chamfer mill from the top, 1 pass per edge." A chamfer at any other angle is a costly finding with its own fixes.
- Scripts and agents now see the commands behind the panel's **Fix chosen** and **Fix all like chosen** buttons as "Fix the chosen row" and "Fix all like this". The buttons and the command ids are unchanged.
- Fixed: **Fix chosen** on a whole row changed nothing and said nothing when one corner could not take the radius (a 6 mm wide T-slot with R3.9). A fix of several corners now rounds the ones that fit, as one undoable fillet, and the panel names the rest: "Rounded 8 of 11 corners with R3.9; 3 at 6 mm wide walls need R3 or less, kept as they were." A fix that fails its check afterwards now says so in the panel too.
- The update asks for your approval again: the plugin uses two more SolidCraft commands, `timeline.add` to test a fillet before it makes it, and `timeline.delete` to take a test, or a fix that failed its check, back.
- Fixed: a fix in a slot twice as wide as the radius (R3 in a 6 mm slot) could be refused with "still finds sharp corners", because a corner across the slot was taken for the rounded one.

## [0.2.2] - 2026-12-11

Published in place of 0.2.1, whose release run stopped before it published anything. It has everything in 0.2.1 and the following.

- New: a pass/fail requirement kept in the design, for example `score>=70 setups<=2 no "cannot be made"`. Give it in the rating dialog's **Pass/fail requirement** field (empty keeps it, `none` removes it). Each rating then starts the panel's score row with **Passed**, **Failed** or **Needs review** and says which terms decided it; the reply of `rate` has it in `requirement`.
- New: a machining intent kept in the design (material, machine, required finish, smallest tool diameter, stock). Set it with **Set the machining intent** in the Plugins menu or the `machinability.set-intent` tool, read it with **Show the machining intent** (`machinability.intent`). Every rating of the design then uses it in place of your settings for the fields it sets, the panel says "Rated with the design's intent: …", and the reply of `rate` says which value came from where.
- New: **Edit intent** at the top of the panel (**Intent** in the Inspect tab) opens **Set the machining intent** filled with the design's intent, or with your settings when the design has none. Every rating and fix now says under the score which it used: "Rated with the design's intent: …" or "No intent in the design: rated with the plugin settings". The machinability web page fills its settings from the intent of a dropped `.sc`.
- New for AI agents: the reply of `rate` has `reply_format` 1 and a JSON Schema in CamCraftLabs (`docs/schemas/machinability-plugin/`), and each finding lists in `fix_calls` the calls that fix it. The README has an Agents section with an example flow.
- The update asks for your approval again: the plugin now keeps data in the design (`storage@0.1`) and uses two more SolidCraft commands, `storage.get` and `storage.set`.

## [0.2.1] - 2026-12-11

Fixes found while taking the 0.2.0 screenshots in SolidCraft 0.61.0, checks for bent sheet parts and wasted stock, and 19 more materials.

- New check: a bent sheet-metal part (one thin thickness, with bends) is named as one. Its score is at most 10, and the verdict adds "better made another way: cut and bent from sheet".
- New check: a closed fold or hem that no tool can enter. Its faces are no longer also listed as an undercut.
- New check: a part that keeps less than 15 % of its stock block, so that most of the block becomes chips.
- 19 more materials: aluminium 6063, 2024 and cast A356, bearing bronze C932, copper C110, tool steels O1 and A2, gray cast iron, UHMW / HDPE, acrylic, ABS, PVC, G10 / FR4, phenolic, carbon fibre, and four woods (softwood, plywood, MDF, hardwood). The list is in order of kind, and the names say what shops buy them as ("Delrin / acetal (POM)", "Mild steel 1018 (cold-rolled / CRS)").
- Fixed: after Rate and after Fix chosen, the panel showed SolidCraft's "The plugin could not refresh after the design changed" banner (its listener used all 1,000,000 fuel). The check that marks the rating out of date now does a small part of that work.
- Fixed: the hole and radius fix had a ribbon button labelled "fix-finding". It now reads "Fix finding", next to Rate and Fix corners in the Inspect tab.
- The score is now the first row of the panel's summary, above the status, so it shows without scrolling.
- A rating made with 0.2.0 counts as out of date once: press Rate again after the update. With the new checks, a sheet part or a part that is mostly chips gets a lower score than in 0.2.0.
- A panel kept by 0.2.0 shows its whole score in the first rows after the update, not half of it under the status.
- When the plugin cannot read its own record of the rated design, SolidCraft's plugin log now says why, and the panel asks you to press Rate again.

## [0.2.0] - 2026-12-11

More checks, more automatic fixes, and a panel that is easier to read.

- Findings are grouped: one row per rule with the points it takes off, then like places together. A click on a place selects its faces and frames them.
- New fixes for holes and small radii: make a hole a through hole, shorten a deep hole, change a hole to the next smaller or larger common drill size, or grow a small filleted radius to your tool. Each is one undoable edit.
- New checks: outside edge rounds and chamfers, too little coolant for the material, and a part that comes close to the machine's travel.
- New settings: coolant, and a machine to pick from a list in place of typing its travel.
- The settings now start at top only (+Z) and a 3 mm smallest tool radius, as the web page does; 0.1.0 started at six sides and 1 mm. The same part may get a different score.
- The panel's status line says what each action did or why it did nothing, and a new Log tab lists the last runs, which you can save to a file for a bug report.
- Fixed: fixing all corners like one was refused with "the design has changed since it was rated" when the shape had not changed. A fix of several corners now rounds all or none, and names the corner that stopped it.
- Parts with many faces rate faster and no longer run out of memory or fuel as easily.
- More freeform (B-spline) faces can be read, and their areas are more accurate.
- The ribbon buttons are now "Rate" and "Fix corners".
- The update asks for your approval again: 512 MiB of memory (was 128 MiB), the clock (for the log), more SolidCraft commands (for the new fixes), and the work folder, which is now named `work-folder-for-step-export`.

## [0.1.0] - 2026-12-10

First release of the machinability plugin.

- A ribbon button and a docked panel rate the design open in SolidCraft: a score, a verdict, the setups it needs, and a table of findings - thin walls, deep holes, sharp inside corners, faces a tool cannot reach, and the other checks of the machinability tool.
- It reads the open design itself: no file to save or pick, no account, and no network.
- The same settings as the machinability web page: material, tool directions, smallest tool radius, stock and machine travel.
- A click on a finding marks its faces; "Apply fix" rounds sharp inside corners in the open design.
