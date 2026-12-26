# The Make it page

One proven way to make a small part, on one sheet of paper, for a person who has never made one (CamCraftLabs#1295). The [machinability tool](machinability.md) says what is wrong with a part. This page says how to make it: the material and the bar to buy, how to hold it, the steps in order with their tools, a careful first speed and feed, what to watch, the finish, and what to measure.

It is advice from the shape of the part and from tables. It changes no score, and it promises neither that a part holds nor that a program is safe. The page says so itself.

## Get the page

- **In SolidCraft:** the **Make it** tab of the [plugin's panel](machinability-plugin.md#make-it). Press **Make it**, answer up to three questions, and the lines come into the tab. A click on a line opens its why. The page to print is `machinability-make-it.html` in the work folder; open it with a web browser.
- **From the command line:** `machinability make part.step` prints the page as text, `--why` with the reason and the source of each line. `--format html > page.html` writes the page to print, and `--format json` the data (`schema` `machinability-worksheet/1`).

The questions are `--load yes|no` (does it carry a heavy load?), `--wet yes|no` and `--slide yes|no` (does something slide on it?). With an answer the page picks the material from its short list. Without one it takes the material of the settings (`--material`). The options of `analyze` (machine, vise width, coolant ...) work here too.

## What is on it

| Part of the page | Where it comes from |
|---|---|
| Another way to make it | The advice of CamCraftLabs#1296, first, when it fits |
| Material | At most three questions and a list of five: 6061, 1018, 304, acetal, brass. The bar is the next size of a seller's list that leaves enough to hold |
| Before you start | The run in the air, glasses, the emergency stop, and what is still missing (soft jaws, a chuck or a collet, a depth that no source gives) |
| The clampings | The block in the vise, then the part turned over, then each other side that has something to cut; with a drawing of the jaws |
| Tools | One end mill that fits every place, or a strong one and a small one, and the drills in order of use |
| Watch out | At most three: what the material asks for, then the findings that cost most |
| Finish | Deburr, then what suits the material and what it does to threads and fits |
| Measure | What can still be corrected while the part is in the vise |

The way is always the same: a block that is thicker than the part is held at its bottom, and the top, the whole outline, the pockets and the holes are cut in one clamping. Then the part is turned over, and the rest of the block is cut off. A thread is cut when its hole is open at both ends.

A part that lies at an angle in the drawing is measured along its own sides, so its page is the one of the same part lying straight (CamCraftLabs#1357). "Before you start" then says by how many degrees to turn it about the Z axis before the programs are made; a page without steps says it when it names a side of the part. A part can lie along the axes and still get this line: a gusset with its inner corner cut is laid along its long side, where a vise holds it. The findings keep the places of the drawing.

A round part that stands upright in the drawing (its axis along Z) and has slots or hollows in its rim gets its full diameter as its size, also when the rim is drafted or rounded. Straight across a slot a caliper reads less, so a line under "Measure" says to measure beside the slots, with both ends on the round (CamCraftLabs#1395). A part drawn on its edge does not get this: its size can be the smaller one across the slots, without the line.

## When it stops

The page gives no steps, only what to solve first, when

- the analysis has a finding that cannot be made or is unsafe,
- no end mill of 1/8 to 1/2 inch fits the narrowest place,
- an end mill must cut deeper than 4 times its size (the setting for the depth ratio): the first one along the outline or in a wide pocket, step or milled hole, or the last one in an opening, a slit or another narrow place,
- the block does not fit in the vise, or no hold is known for a clamping. The jaws must close on enough metal: a thin leg, two free walls with air between them, a strip lower than the least grip, or a part that stands far out over nothing is no hold. Tape and glue are none either.

## The numbers

Each number is in `data/machinability/worksheet.json` with its public source and page. Where no page that we opened gives one, the page says what to look up:

- **Speed and feed:** half of the speed of the source, and never faster than the machine of the settings.
- **Depth of a layer:** a quarter of what the source allows in a slot. No source gives one for acetal, so the page says to look it up before the first cut.
- **Bars:** no list was found for acetal and brass, so the page gives the least size of the block.
- **Coolant:** the drill feeds are for coolant that runs; without it, 0.6 of them. Stainless steel is not cut without it.

These are our own choices, named in the code: 0.5 mm to clean the top (1 mm at most), 2.5 mm free above the jaws, at least 8 mm in the jaws, 3 mm more than the part in width and length, and 1 mm that a drill goes past its point. The limits of a hold are in the [decision](decisions/1295-make-it.md).

## The example parts

`data/machinability/make-it/` has five simple, useful parts, made by `tools/solidcraft-parts/make-it/make.sh` with SolidCraft headless: a bracket, a spacer block, a soft jaw (make two for a pair), a knob, and a cover with a pocket. CI makes the page of each, prints it on Letter and on A4, and fails when one needs a second side; the PDFs are the `make-it-pages` artifact of the run.

## Limits

- A small part, held in a vise. Not a part with more than 150 faces in the plugin, not a round part on a lathe, not clamps on a table.
- It does not know the condition of the machine, the real size of the bar, the force of the vise or the program.
- A slit without a floor counts as a narrow place when its two walls are flat and parallel, however short the piece is over which they lie opposite each other ([#1412](https://github.com/mkinney/CamCraftLabs/issues/1412)). One between round walls or walls at an angle, or a gap between two corners that do not pass each other, is not found, so look at it yourself.
- Of two end mills, the first one cuts the pockets, steps and milled holes where it fits, and the last one the narrow places. A pocket with one narrow spot or one small corner counts as narrow, and so does each opening, with the full height of the part. So a small slot beside a wide, deep opening can still stop the page.
- A small inside corner of the outline is cut with the last end mill. When that one is too short, the page keeps its steps and says that metal stays in the corner.
- Without coolant that runs, the page lowers the feed of a drill and not its speed, which is half of the source's already.
- Only a turn about the Z axis is taken out: a part that is tilted must be laid flat first. A part with no flat side and no round outline, or with a sloped round side only (a cup), can get a block 1 mm longer at another angle. A part whose sides are neither flat nor round can get another page when it is turned past 45 degrees, since its front and its side then change places.
- It names the faces that it has no step for (rounds and slopes) and does not say how to cut them.
- No translation was read by a native speaker yet.

The code is `crates/machinability/src/worksheet/`. Decision: [decisions/1295-make-it.md](decisions/1295-make-it.md).
