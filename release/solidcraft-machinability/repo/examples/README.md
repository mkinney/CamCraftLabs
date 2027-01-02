# Examples

Small made-up parts to try [Machinability](../README.md) with. Each one shows one thing that it tells
you, and what to do about it. All sizes are in millimetres.

Open the `.sc` file in SolidCraft and click **Check part**. The first time it shows its settings: click
**Apply**. The faces of the problem turn blue, and the score is in the list of the tab **All**. The
numbers below are for the settings as they come (aluminium 6061, the tool from the top, a 6 mm end mill
as the smallest tool), except where the text says otherwise. The `.step` file is the same part for any
other CAD program, or for the
[web page](https://labs.craftydevs.org/machinability/).

The answer above the tabs and the word of the score can differ. With nothing to fix and only one thing to
consider, the answer is already "Can be made, but costly", also when the score is high and its word is "easy".

## A bracket that is good as it is

![A flat bracket with rounded corners, a window and four holes. The panel says: ready to make, nothing to fix.](1-good-bracket.png)

A plate, 90 x 60 x 12, with a window and four 6.5 mm holes. The corners of the window are round
(R6), so an end mill can cut them, and the holes are short and have room around them. One clamping is
enough. There is nothing to change.

- As drawn: score 100, easy, 1 setup: top. Found: nothing.
- Files: [1-good-bracket.sc](1-good-bracket.sc), [1-good-bracket.step](1-good-bracket.step)

## A pocket with sharp inside corners

![A tray with a square pocket. The walls of the pocket are blue. The panel says: can't be made yet, sharp inside corner, 4 places.](2-sharp-pocket.png)
![The same tray. The four corners of the pocket are now round. The panel says: ready to make, nothing to fix.](2-sharp-pocket-after.png)

An end mill is round, so it cannot leave a sharp upright corner inside a pocket. The four corners of
this tray are one problem in four places. Click **Fix this** in the tab **Fix**: it rounds
the corners with R3.9, a little more than the radius of a 6 mm end mill.

- As drawn: score 69, costly, but possible; sinker EDM for sharp inside corners, 1 setup: top. Found: 4 x MACH-SHARP-CORNER.
- After the change: score 100, easy, 1 setup: top. Found: nothing.
- Files: [2-sharp-pocket.sc](2-sharp-pocket.sc), [2-sharp-pocket.step](2-sharp-pocket.step), after the change [2-sharp-pocket-after.sc](2-sharp-pocket-after.sc), [2-sharp-pocket-after.step](2-sharp-pocket-after.step)

## A deep, narrow slot

![A block with a narrow slot in the top. The walls of the slot are blue. The panel says: deep and narrow pocket or slot.](3-deep-slot.png)
![The same block with a wider slot. The panel says: ready to make, nothing to fix.](3-deep-slot-after.png)

The slot is 6 wide and 30 deep: 5 times as deep as it is wide. The long thin tool for it bends and
chatters. The limit here is 4 times, so an 8 mm slot of the same depth (3.75 times) is fine.
**Fix this** makes it 7.94 wide, for a 5/16 inch end mill. Three checks see the same slot: its floor, its
width and its two round ends.

- As drawn: score 75.6, moderate, 1 setup: top. Found: 1 x MACH-DEEP-NARROW, 2 x MACH-DEEP-RADIUS, 1 x MACH-SLOT-DEPTH.
- After the change: score 100, easy, 1 setup: top. Found: nothing.
- Files: [3-deep-slot.sc](3-deep-slot.sc), [3-deep-slot.step](3-deep-slot.step), after the change [3-deep-slot-after.sc](3-deep-slot-after.sc), [3-deep-slot-after.step](3-deep-slot-after.step)

## A wall that is too thin beside a hole

![A bar with two holes. One is very near the long side; that hole and that side are blue. The panel says: hole too near a side face.](4-thin-wall.png)
![The same bar with both holes in the middle of its width. The panel says: ready to make, nothing to fix.](4-thin-wall-after.png)

The middle of the second 8 mm hole is 4.8 from the side, so only 0.8 is left beside it. The drill can
push such a thin wall out. Here the hole goes to the middle of the bar, like the first one.

- As drawn: score 92, easy, 1 setup: top. Found: 1 x MACH-HOLE-EDGE.
- After the change: score 100, easy, 1 setup: top. Found: nothing.
- Files: [4-thin-wall.sc](4-thin-wall.sc), [4-thin-wall.step](4-thin-wall.step), after the change [4-thin-wall-after.sc](4-thin-wall-after.sc), [4-thin-wall-after.step](4-thin-wall-after.step)

## Four holes

![A block with four holes in a row. The small one is blue. The panel lists a deep hole, and a hole whose diameter is not a common drill size.](5-holes.png)
![The same block with a 13 mm and an 8 mm hole in their place. The panel says: ready to make, nothing to fix.](5-holes-after.png)

From left to right: 8 mm is a common drill. 13.2 mm is not: take 13. The 4 mm hole is 20 deep, 5 times
its size. Machinability says why that is a problem: "chips do not leave, coolant does not arrive and the
drill wanders. Beyond about 3 diameters the drill must be pecked", that is, drilled in short steps with
the drill pulled out between them. Here the hole becomes 8, which is 2.5 times.
The last one, 6.8 mm, is no problem: Machinability says that it looks like the drill for an M8 thread.
**Confirm threads**, in the ribbon of the workspace **Machinability**, keeps that in the design.

- As drawn: score 90, easy, 1 setup: top. Found: 1 x MACH-HOLE-DEEP, 1 x MACH-HOLE-SIZE.
- After the change: score 100, easy, 1 setup: top. Found: nothing.
- Files: [5-holes.sc](5-holes.sc), [5-holes.step](5-holes.step), after the change [5-holes-after.sc](5-holes-after.sc), [5-holes-after.step](5-holes-after.step)

## A part that needs two setups

![A see-through housing plate with one pocket in the top and one in the bottom. The panel lists: number of setups, score 98 of 100.](6-two-setups.png)
![The same plate with both pockets in the top. The panel says: ready to make, nothing to fix.](6-two-setups-after.png)

One pocket is in the top and one is in the bottom, so somebody has to rotate the part and find its
place again. The part is drawn see-through, so that you see both. With both pockets in the top, one
clamping is enough. For this example set the tool directions to **Six sides** in **Settings**; with the
tool from the top only, the lower pocket cannot be reached at all.

- As drawn: score 98, easy, 2 setups: top, bottom. Found: 1 x MACH-SETUPS.
- After the change: score 100, easy, 1 setup: top. Found: nothing.
- Files: [6-two-setups.sc](6-two-setups.sc), [6-two-setups.step](6-two-setups.step), after the change [6-two-setups-after.sc](6-two-setups-after.sc), [6-two-setups-after.step](6-two-setups-after.step)

## A turned part

![A round bushing with a flange and a narrow bore. The bore is blue. The panel says: deep hole, make it shorter or larger in diameter.](7-turned-bushing.png)
![The same bushing with a wider bore. The panel says: this is round nearly everywhere, turn it on a lathe from a round bar.](7-turned-bushing-after.png)

A bushing with a flange is round nearly everywhere, so the tab **All** says to turn it on a lathe, from
a round bar at least 50 thick and 45 long. Its 10 mm bore is 45 deep, 4.5 times its size; a 16 mm bore
(2.8 times) is easy to drill.

- As drawn: score 92, easy, 1 setup: top. Found: 1 x MACH-HOLE-DEEP.
- After the change: score 100, easy, 1 setup: top. Found: nothing.
- Files: [7-turned-bushing.sc](7-turned-bushing.sc), [7-turned-bushing.step](7-turned-bushing.step), after the change [7-turned-bushing-after.sc](7-turned-bushing-after.sc), [7-turned-bushing-after.step](7-turned-bushing-after.step)
