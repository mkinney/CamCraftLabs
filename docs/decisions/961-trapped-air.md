---
issue: 961
summary: "mold air finds the pockets where air cannot rise out of a silicone mold, for both pours, from the shape alone; every pocket is reported with its height and volume, with no allowed size"
---

## CamCraftLabs#961 - Trapped air in a silicone mold, from the geometry

**Decided.** `mold air` checks two pours: the silicone round the part, and the resin or metal in the part's own shape, by default turned over between the two.

1. Air at a height gets out when a path leads to the open without going lower than that height. The part is cut by vertical lines on a square grid (200 steps along its longer side). The heights on the lines are exact, and so is the test whether a wall stands between two neighbouring lines. So a wall thinner than the grid still parts two rooms; only the areas depend on the step. Lines are neighbours along X, along Y and across the corners of the grid: without the corners, a rib up to 1.4 steps thick that runs at an angle fell apart into rooms, and all but one were lost.
2. A pocket counts when the mesh has a high point in it, or when it covers a block of neighbouring lines (where two bodies touch along an edge, the mesh hides a high point). Without this, a slanting ridge gives small false pockets between the lines. A high point whose pocket is under 0.1 mm high (the reader's mesh deflection), or falls between the lines, is counted in a note and not measured.
3. The mold is taken as open at the part's highest point while it is filled, and the master as clear of the board. The output says both. A high point up to 0.1 mm lower is at the opening too, because two crests of one height differ by as much in the reader's mesh. So the air under a crest that is really up to 0.1 mm lower is not reported.
   A crown, a tip or a thin rib between the grid lines gets columns of its own. It joins a grid line only where no surface of the part stands between the two, and only down to the level at which they meet, so a thin rib at the opening does not open the boss beside it. A high point belongs to the room that it joins highest up, because the top of a rib also joins the slanting plate at its foot.
   A grid line that runs through an edge or a vertex of the mesh crosses exactly one of the triangles there: the line counts as moved by an endless small step, always to the same side, and the side is an exact sum on a lattice of 2^-30 mm. Vertices that faces share are made one first (0.0001 mm). So the pockets and their volumes do not depend on how a face is divided into triangles; the count in the note about small high points can ([1218-air-thin-dense-note.md](1218-air-thin-dense-note.md)). Without this, a line lost both its crossings, counted as free space, and opened a real pocket.
4. New rule `RESIN-AIR`, costly. No source gives an allowed pocket size, so there is no limit: each pocket is shown with its height and volume.
5. A mesh with more than 0.1 % of its edge length open is refused, because "no pockets" would mean nothing there.
6. `--pressure` gives the size of the trapped air by Boyle's law. The finding stays.

**Why.** The issue asks for every pocket for the chosen pour direction, with its faces, height and volume. The example parts of CamCraftLabs#970 give the known answers: 3.6 cm3 for the blind pocket facing down and none facing up, and none for the fluted cup.

**Dropped.** The high points of `silicone_vents.rs` alone: they say where air collects, not how much stays or where it gets out. A voxel grid: its heights are as coarse as its cells, and a thin wall between two cells is lost.

**Limits.** A width is good to one step of the grid, and a rib or slot thinner than a step can read far too small; the output says so and gives the step. A way out that is narrower than the grid and lies between the lines is not seen, so its pocket is reported too large. A space with no other way out is then counted as closed space, in a note with its volume, and not as a pocket. The table of CamCraftLabs#970 says "silicone or resin" for the blind pocket facing down. In the filled mold that pocket is a silicone core, so only the silicone pour can trap the 3.6 cm3 there.

**Cost to change.** Viscosity, pot life and gaps that fill slowly are separate checks on the same pockets. The plugin's silicone process can call `air::air` and show its report.
