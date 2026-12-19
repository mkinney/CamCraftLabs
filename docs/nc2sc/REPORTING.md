# Reporting a problem with the G-code to SolidCraft converter

The converter is [`gcode-sim`](../tools/gcode-sim.md). Thank you for reporting.

This project is built "clean room": its authors may not read certain G-code (the clean-room rules in [AGENTS.md](../../AGENTS.md#clean-room-the-same-as-camcraft)). Please follow the rules below, or we have to delete the report unread. This repository is public, so anyone can read what you post.

Before you report, check [what the converter does not do](#what-the-converter-does-not-do-not-bugs).

## Never attach

- **G-code made by Autodesk Fusion, HSMWorks or Inventor CAM**, or any post processor file (`.cps`) from them, in full or in part, pasted or attached, also not in a screenshot.
- **Probing macros** from Renishaw or the FANUC probing option (for example `O9810`, `O9811` and the other `O9xxx` probe programs, or their calls with arguments).
- Customer drawings, part numbers, company names or anything you may not share.

If you only have such a file, do not send it. Describe the problem in your own words and make a small example instead (below).

## Good to attach

- A **small G-code file you wrote by hand**, or one made by CamCraft or by an open-source CAM program, that shows the problem. Ten to fifty lines is ideal.
- The **control** it is for (make and model, for example "Tormach PathPilot", "Haas NGC", "FANUC 0i-MF"), and if you know it, the manual and page that says how the control behaves for the lines in question. Say it in your own words; do not copy the manual's text.
- **Stock and origin:** stock size and where X0 Y0 Z0 is (top centre, corner and so on).
- **What you expected** and **what the converter showed**. A screenshot of SolidCraft is fine, as long as it shows only your example.
- The converter version (`version` in the JSON report, or the commit you built) and the SolidCraft version.

## Where

Open an issue with the [G-code converter problem form](https://github.com/mkinney/CamCraftLabs/issues/new?template=nc2sc-problem.yml). It adds the label `nc2sc`.

## What the converter does not do (not bugs)

Check this list before you report. These are known limits of this version (level 1, CamCraftLabs#668).

- **3-axis milling with a vertical tool only.** No lathe or turning, no 4th or 5th axis, no mill-turn, no wire EDM, laser or plasma. An A, B, C, U, V or W word is an error, and so is G43.4.
- **It is not 2D only, and it does not make an editable model.** It follows 3D tool paths, and the result is a mesh (STL, 3MF), with no features or sketches.
- **Command line only.** There is no SolidCraft plugin; import the STL or 3MF file into SolidCraft.
- **Controls:** LinuxCNC, Tormach PathPilot, FANUC, Centroid CNC12 and Haas, chosen with `--control`. There is no setting for any other control (for example Siemens SINUMERIK, HEIDENHAIN, Okuma OSP, Mazak, Mach3/4 or GRBL); its program may give errors or be read wrongly.
- **No undercuts.** The stock keeps one material height for each grid cell (Z-dexels), so a cut under a ledge also removes the ledge in the result.
- **Tool shapes:** flat, ball, bull-nose, drill and chamfer only. T-slot, dovetail, lollipop, back-chamfer and thread mills cannot be described. A tool comes from the `--tools` table or from a CamCraft tool comment; without one, its moves are not simulated (an error). Moves before the first tool change (M6) are not simulated either.
- **Cutter compensation (G41/G42) is not applied.** The path is simulated as programmed, and this is an error, so the run cannot pass.
- **Not simulated, each an error:** macros and variables (`#`, `[`, IF, WHILE, G65), subprograms (M97, M98, M99, M198, O-words), probing, G10, G52 and G92 offsets, coordinate rotation (G68), scaling and mirroring (G51), polar coordinates (G16), and any other G code that the converter does not interpret (for example the Haas pocket and bolt-hole cycles).
- **Canned cycles:** G73, G74, G76 and G81 to G89, in the XY plane (G17) only. Each hole is cut as one straight feed to the bottom, with the diameter of the tool: no pecks, dwells, thread form (tapping), fine-boring shift (G76) or back boring (G87). Thread milling shows only the tool's motion.
- **Work offsets:** G54 to G59 and the others are all taken as one zero.
- **Start position:** at the start, and after a tool change, G28, G30 or G53, the tool is taken to be above the stock. A move of X or Y to a machine position with Z below the stock top is an error.
- **Units:** if a program moves before G20 or G21, the converter takes the unit from `--units` (a note). Without `--units` it takes mm and reports an error.
- **Decimal points:** for FANUC and Haas, a length without a decimal point (`Z-5`) is an error, because the control may read it in the smallest unit.
- **Resolution:** walls are placed to within half a grid cell (`--res`, 0.1 mm unless you change it), and smaller features may be lost.
- **STEP models** (builds with `--features step`): curved faces are meshed coarsely, so a hole wall can show a false over-cut of about 1.1 % of the hole radius. Use a fine STL for tight tolerances.
- **Comparison:** the stock bottom, and the sides below the cut, are not compared with the model.
- **Not checked:** tool holder, shank and flute length, fixtures and vises, feeds and speeds, cycle time and machine travel limits.

## For maintainers and agents triaging

- If a report contains Autodesk-made G-code, a `.cps` file or a probing macro: **do not open or read the attachment.** Hide the comment (or ask GitHub support to delete the file), reply with a link to this page, and ask for a hand-made example. If it is in the text of the issue itself, which cannot be hidden, stop reading and ask a repository admin to delete the issue.
- Tests and fixtures may only use G-code we wrote, CamCraft output, or open-source CAM output with a compatible licence. Record where each fixture came from ([the fixture rule](../../crates/gcode-sim/tests/README.md)).
- Control behaviour is cited from the control manual (page number), in our own words.
