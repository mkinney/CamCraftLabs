# Examples

Small made-up parts to try [Machinability](../README.md) with. Each one shows one thing that it tells
you, and what to do about it. All sizes are in millimetres.

Open the `.sc` file in SolidCraft and click **Check part**; the numbers below are for the settings as
they come (aluminium 6061, the tool from the top, a 6 mm end mill as the smallest tool), except where
the text says otherwise. The `.step` file is the same part for any other CAD program, or for the
[web page](https://labs.craftydevs.org/machinability/).

## A bracket that is good as it is

![A flat bracket with rounded corners, a window and four holes. The panel says that no problems were found.](1-good-bracket.png)

A plate, 90 x 60 x 12, with a window and four 6.5 mm holes. The corners of the window are round
(R6), so an end mill can cut them, and the holes are short and have room around them. One clamping is
enough. There is nothing to change.

- As drawn: score 100, easy, 1 setup: top. Found: nothing.
- Files: [1-good-bracket.sc](1-good-bracket.sc), [1-good-bracket.step](1-good-bracket.step)

## A pocket with sharp inside corners

![A tray with a square pocket. Its four upright inside corners are marked as impossible to cut.](2-sharp-pocket.png)
![The same tray. The four corners of the pocket are now round and the panel shows no problem.](2-sharp-pocket-after.png)

An end mill is round, so it cannot leave a sharp upright corner inside a pocket. The four corners of
this tray are one problem in four places. Choose it in the list and click **Fix chosen**: it rounds
the corners with R3.9, a little more than the radius of a 6 mm end mill.

- As drawn: score 39, impossible on 3-axis as designed, 1 setup: top. Found: 4 x MACH-SHARP-CORNER.
- After the change: score 100, easy, 1 setup: top. Found: nothing.
- Files: [2-sharp-pocket.sc](2-sharp-pocket.sc), [2-sharp-pocket.step](2-sharp-pocket.step), after the change [2-sharp-pocket-after.sc](2-sharp-pocket-after.sc), [2-sharp-pocket-after.step](2-sharp-pocket-after.step)

## A deep, narrow slot

![A block with a narrow slot in the top. The slot is marked as deep and narrow.](3-deep-slot.png)
![The same block with a wider slot and no problem in the panel.](3-deep-slot-after.png)

The slot is 6 wide and 30 deep: 5 times as deep as it is wide. The long thin tool for it bends and
chatters. The limit here is 4 times, so an 8 mm slot of the same depth (3.75 times) is fine.
Three checks see the same slot: its floor, its width and its two round ends.

- As drawn: score 75.6, moderate, 1 setup: top. Found: 1 x MACH-DEEP-NARROW, 2 x MACH-DEEP-RADIUS, 1 x MACH-SLOT-DEPTH.
- After the change: score 100, easy, 1 setup: top. Found: nothing.
- Files: [3-deep-slot.sc](3-deep-slot.sc), [3-deep-slot.step](3-deep-slot.step), after the change [3-deep-slot-after.sc](3-deep-slot-after.sc), [3-deep-slot-after.step](3-deep-slot-after.step)

## A wall that is too thin beside a hole

![A bar with two holes. One is very near the long side, and the thin wall beside it is marked.](4-thin-wall.png)
![The same bar with both holes in the middle of its width, and no problem in the panel.](4-thin-wall-after.png)

The middle of the second 8 mm hole is 4.8 from the side, so only 0.8 is left beside it. The drill can
push such a thin wall out. Here the hole goes to the middle of the bar, like the first one.

- As drawn: score 92, easy, 1 setup: top. Found: 1 x MACH-HOLE-EDGE.
- After the change: score 100, easy, 1 setup: top. Found: nothing.
- Files: [4-thin-wall.sc](4-thin-wall.sc), [4-thin-wall.step](4-thin-wall.step), after the change [4-thin-wall-after.sc](4-thin-wall-after.sc), [4-thin-wall-after.step](4-thin-wall-after.step)

## Four holes

![A block with four holes in a row. The hole of an odd size and the thin deep hole are marked.](5-holes.png)
![The same block with a 13 mm and an 8 mm hole in their place, and no problem in the panel.](5-holes-after.png)

From left to right: 8 mm is a common drill. 13.2 mm is not: take 13. The 4 mm hole is 20 deep, 5 times
its size, and a plain drill is good for about 3 times: make it 8, or drill it slowly in short steps.
The last one, 6.8 mm, is no problem: Machinability says that it looks like the drill for an M8 thread.
**Confirm threads** keeps that in the design.

- As drawn: score 90, easy, 1 setup: top. Found: 1 x MACH-HOLE-DEEP, 1 x MACH-HOLE-SIZE.
- After the change: score 100, easy, 1 setup: top. Found: nothing.
- Files: [5-holes.sc](5-holes.sc), [5-holes.step](5-holes.step), after the change [5-holes-after.sc](5-holes-after.sc), [5-holes-after.step](5-holes-after.step)

## A part that needs two setups

![A housing plate with one pocket in the top and one in the bottom. The panel says two setups: top, bottom.](6-two-setups.png)
![The same plate with both pockets in the top. The panel says one setup.](6-two-setups-after.png)

One pocket is in the top and one is in the bottom, so somebody has to turn the part over and find its
place again. With both pockets in the top, one clamping is enough. For this example set the tool
directions to **Six sides** in **Settings**; with the tool from the top only, the lower pocket cannot
be reached at all.

- As drawn: score 98, easy, 2 setups: top, bottom. Found: 1 x MACH-SETUPS.
- After the change: score 100, easy, 1 setup: top. Found: nothing.
- Files: [6-two-setups.sc](6-two-setups.sc), [6-two-setups.step](6-two-setups.step), after the change [6-two-setups-after.sc](6-two-setups-after.sc), [6-two-setups-after.step](6-two-setups-after.step)

## A turned part

![A round bushing with a flange and a narrow bore. The bore is marked as deep, and the panel says to turn the part on a lathe.](8-turned-bushing.png)
![The same bushing with a wider bore. The panel still says to turn it on a lathe.](8-turned-bushing-after.png)

A bushing with a flange is round nearly everywhere, so Machinability says to turn it on a lathe, from
a round bar at least 50 thick and 45 long. Its 10 mm bore is 45 deep, 4.5 times its size; a 16 mm bore
(2.8 times) is easy to drill.

- As drawn: score 92, easy, 1 setup: top. Found: 1 x MACH-HOLE-DEEP.
- After the change: score 100, easy, 1 setup: top. Found: nothing.
- Files: [8-turned-bushing.sc](8-turned-bushing.sc), [8-turned-bushing.step](8-turned-bushing.step), after the change [8-turned-bushing-after.sc](8-turned-bushing-after.sc), [8-turned-bushing-after.step](8-turned-bushing-after.step)
