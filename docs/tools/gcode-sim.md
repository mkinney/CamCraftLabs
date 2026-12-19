# gcode-sim

[All tools](../../README.md#utilities)

Reads a posted 3-axis milling program for a named control, removes material from a stock block with the program's tools, and shows what the program actually cuts before any metal is cut. It reports rapids that cut stock, cuts with the spindle stopped and steep feed plunges. It writes the machined part as STL and 3MF. With a model it gives the deviation: the worst over-cut and the worst material left, the program lines that cause them, pass or fail at a tolerance, and a colour map (PLY and 3MF, a colour on each vertex). Level 1 of CamCraftLabs#668; the decisions are in [docs/decisions/668-gcode-sim.md](../decisions/668-gcode-sim.md).

```sh
cargo run --release -p gcode-sim -- part.nc --control tormach --stock 101.6,76.2,19.05 \
    --model part.stl --tol 0.05 --res 0.1 --facts data/ncfacts --out sim/ --format brief
# a STEP model needs the optional STEP reader:
cargo run --release -p gcode-sim --features step -- part.nc --control haas --stock model,2,0.5 --model part.step
```

- `--control`: `linuxcnc`, `tormach`, `fanuc`, `centroid` or `haas`. The control changes what the program cuts in a few places (arc centre modes, the G98 return level, the repeat word of a cycle, the arc radius check); each rule has its manual page in the report.
- `--stock`: a size `X,Y,Z` in mm (centred on X0 Y0, top at Z0), a box `xmin,ymin,zmin,xmax,ymax,zmax`, or `model,XY,TOP` (the model's box grown by the margins).
- `--tools`: one line a tool, `<T> <flat|ball|bull|drill|chamfer> <diameter> [r=<corner>] [angle=<deg>]`, and `units mm` or `units inch` lines. A tool that is not in the table is read from CamCraft's tool comment, for example `(T31 ... - BULL-NOSE D0.25 R0.003)`; a drill or chamfer comment gives its angle only as `<N>deg` in the name.
- `--model`: STL (binary or text), or STEP with `--features step`. `--model-units` and `--model-offset X,Y,Z` place it in the program's work coordinates.
- `--facts`: the ncfacts folder; a G or M code that the control's facts do not name is reported.
- `--other-setup xmin,ymin,xmax,ymax` (mm, repeatable): another setup removes the uncut stock in this rectangle. See below.
- `--probe X,Y`: prints the top of that column and the program line that last cut it.

Exit status 0: no error and the deviation within tolerance; 1: an error or out of tolerance, or a rebuilt model that is not the whole cut; 2: a usage or input error.

## Rebuild an editable model

```sh
cargo run --release -p gcode-sim -- part.nc --control linuxcnc --stock 0,0,-9.525,50.8,38.1,0 \
    --rebuild --out sim/ --format brief
solidcraft-cli run sim/part.solidcraft.json --save part.sc --out part.step
```

`--rebuild` turns a 2.5D program back into features and writes them as a SolidCraft command script. The second command makes the design (`.sc`), where each feature can be edited, and a STEP file. The features are:

- *Floors*: each flat floor is a sketch and a cut (`Face`, `Step` or `Pocket`), with lines and true arcs and the islands that stay standing. The outline comes from the tool paths, not from the grid, so it has the exact sizes of the program. A round pocket is a `Bore`.
- *Holes*: each place that a drill or a cone tool goes straight down, with its point angle. Pecks are one hole.

Each name has the program lines that cut the feature. Curves that differ by less than 0.4 of `--tol` become one, so the rounding of a program does not make extra corners.

The features are then compared with the simulation, column by column. A column may differ by the width of one cell at a wall and by `--tol` in Z. What does not fit in these features is listed with its tool and lines ("not rebuilt"), in the output, in the report (`rebuild`) and in the script's note, and the exit status is 1. Ball-nose surfaces, chamfers along an edge, the corner radius of a bull-nose tool and ramps that stay in the part are in this group. So is a floor smaller than four cells: it gets no feature, but its columns still count, so the run fails; use a finer `--res` to rebuild it. A program with errors is rebuilt too, with a warning in the script's note.

A CI lane runs the scripts of three programs in SolidCraft 0.58.0 and compares the STEP files with the programs (`tools/gcode-rebuild/check.sh`).

## How the deviation is measured

The stock is a Z-dexel grid: one material column for each XY cell. For each column, gcode-sim takes the top of its material and measures the distance to the nearest model surface. The point is an over-cut when it lies inside the model and material left when it lies outside. Model material that is gone above the top is an over-cut too, so a deep gouge is found when its floor is near another surface of the model. A wall is found to within half a cell, so use a resolution no larger than the tolerance.

The stock must hold the model: when the model reaches out of it by more than the tolerance, the run fails (`model-outside-stock`). Check `--stock` and `--model-offset` then.

Material over the model that the program never cut fails the run, because a missing operation looks exactly like that. When another setup removes it, name its rectangle with `--other-setup`; the report lists each rectangle and how many columns it excused (`uncut_columns_excluded`). Inside a rectangle, an over-cut and material left by a cut of this program still fail.

## Limits

3 axes with a vertical tool only (no undercut, T-slot or side cutter); cutter compensation, G10, G52, G68, G92, scaling, polar coordinates, subprograms, macro statements, probing moves and any other G code that gcode-sim does not interpret are not applied, and each is an error where it appears, so the run cannot pass; on FANUC and Haas a length without a decimal point is an error, because the control may read `Z-5` as 0.005 mm; a G28, G30 or G53 move of X or Y with Z below the stock top is an error; all work offsets are taken as one zero; the tool holder and shank are not checked. A STEP model read with `--features step` is meshed to within a tenth of `--tol` of its curved faces, so a round wall reads right at the tolerance; a freeform face has at most 256 steps each way, so a very large one can be further off. An STL model is compared as it is: export it with a chord error well below `--tol`, because coarse facets show as a false deviation on round walls and can hide a real one.
