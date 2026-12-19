# gcode-sim

The G-code to SolidCraft converter: it simulates a posted 3-axis milling program on a stock block and writes the machined part as STL and 3MF. Usage is in [docs/tools/gcode-sim.md](../../docs/tools/gcode-sim.md). To report a problem, read [REPORTING.md](../../docs/nc2sc/REPORTING.md) first.

## What the converter does not do (not bugs)

These are known limits of this version (level 1, CamCraftLabs#668).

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
