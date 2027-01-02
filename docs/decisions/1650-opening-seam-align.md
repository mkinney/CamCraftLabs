---
issue: 1650
summary: "Each loop is shifted by whole periods into the widest loop's range before the triangulation, so an opening keeps its hole wherever the surface's seam is; tested at each 45 degrees of seam, in the mesh and through the whole check"
---

## CamCraftLabs#1650 - An opening lands outside the unrolled band when the seam is on the other side

**Decided.** Before a face is triangulated, `uvloop::align` puts every loop into the
widest loop's range along each coordinate the surface repeats on (a cylinder: the arc round
its axis): each loop is shifted by a whole number of periods, chosen so that as little of it as
possible lies outside that range, and of those the shift nearest to where the loop was. The
widest loop is the reference and not the first one, because the bounds of a STEP face are a
set: a file may list an opening before the outer loop, and a second opening would then be lined
up with the first opening and not with the band. A shift by whole periods moves every point of a
loop to the same point of the surface, so the 3D points and the triangulation agree as before; only the unrolled place of the loop
changes. The fix sits in the mesher, after the loops are read and before the poles are opened,
so every chart that closes on itself gets it (the plane has no period and is untouched).

**Why.** `mesh_face` unrolls the loops one by one from the first point of the first loop: a
boundary point is mapped to the nearest place of the periodic coordinate to the point before it.
An opening that lies further than half a period from the first loop's start (a drill into a
cross bore whose seam is on the other side) is unrolled outside the band the face is unrolled
to, its triangles fall outside the boundary and are dropped, and the opening stays covered: the
wall's mesh is too large and the drilled wall is called an undercut although a drill cuts it.
The issue's part shows it: a D12 bore with its seam at 0 degrees meshes to 1522 mm2 against an
exact 1487.9 mm2, and the D5 wall above it gets "MACH-UNDERCUT, 5% unreachable"; at 180 degrees
the same part is right. Shifting by whole periods is the only change that keeps every loop on
the surface it was read from, and the mesher's own `inside` test then cuts the hole as it
always did.

**Dropped.** Re-anchoring the unrolling of the later loops to the middle of the first loop's
range instead of its first point: it fixes the same case but changes the place of every loop
for every part, where the shift changes nothing unless a loop really lands outside. Cutting
the face into pieces at the seam so that each opening is near the start: that rewrites the
whole unrolling and the seam handling of `closed_loop` for one case. Asking the STEP reader to
write the loops in a better place: the reader copies what the file says, and files differ; the
mesher must take them as they are. At 90 degrees the seam runs through the opening itself and
a conforming file writes the wall as one loop that dips into the opening (no hole loop at
all); that case needs no shift and is tested as it is written.

**Cost to change.** Low. `align` is one function called at one place; a chart with a second
period (a torus) gets the same treatment per coordinate, and dropping the call restores the old
behaviour.

## The tests prove the opening and the wall, at each 45 degrees of seam

**Decided.** Two tests. `tests/opening_seams.rs` meshes the bore of the issue's part with its
seam at each 45 degrees (and the one-loop form at 90 degrees) and compares the area of the mesh
and of the boundary with the exact area of the wall by quadrature, at every seam; no triangle
may land off the wall. It also meshes a wall with two openings in every order of its three
loops, at each 15 degrees of seam clear of the openings.
`tests/drilled_into_bore.rs` writes the issue's part as STEP text (a block 40 x 40 x 30, a D12 bore along Y with its seam at each 45 degrees away from the drill, an
upright D5 hole from the top into it) and runs the plugin's reader and the machinability check:
the drilled wall gets no MACH-UNDERCUT at any seam, and the bore itself still does, being out
of reach from the top. Both tests fail on the part of main before the fix (seam 0 degrees).

**Why.** The issue asks for the opening to stay open wherever the seam is, with the mesh area
against the exact area at each 45 degrees, and for no undercut on the drilled wall. The mesh
test proves the mesher at every seam angle; the STEP test proves the answer the user sees, the
finding on the wall, through the same reader and check the page uses. The bore's own undercut
is asserted too, so the test cannot pass on a part whose bore never meshes at all.

**Dropped.** Rotating the whole part instead of the seam: the seam is a property of the surface
in the file, and turning the part turns the seam with it. A random seam sweep as in the
`domes` tests: the eight named angles are the ones the issue asks for, and each is a round
number that a reader of the test can check by hand.
