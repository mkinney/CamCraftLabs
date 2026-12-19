---
issue: 618
summary: "mold check `--process rotational` (HDPE, LDPE) on the part's outside skin: ROTO-CORNER 3/16 in, ROTO-ANGLE under 90 deg (our reading of 45 and 75 deg), ROTO-WALL 0.05 in, ROTO-PASSAGE skin to skin under 4 x the wall where the hollow is behind it, ROTO-BOSS over 1.5 x the wall (our own), ROTO-PANEL note over 250 mm across (our own), with the undercut and draft rules of injection; the outside skin is the skin not joined to the inside one, or for an open part the more open face of each wall; taper, threads and shrinkage are table rules only; no gate, runner, shot, clamp or weld-line rule; `mold make` and **Make mold** refuse it; AMCP 706-312 (1975) at the issue's pages, read by the first review"
also_issue: 618
also_summary: "mold check `--process rotational` (HDPE, LDPE) on the part's outside skin: ROTO-CORNER 3/16 in, ROTO-ANGLE under 90 deg (our reading of 45 and 75 deg), ROTO-WALL 0.05 in, ROTO-PASSAGE skin to skin under 4 x the wall where the hollow is behind it, ROTO-BOSS over 1.5 x the wall (our own), ROTO-PANEL note over 250 mm across (our own), with the undercut and draft rules of injection; the outside skin is the skin not joined to the inside one, or for an open part the more open face of each wall; taper, threads and shrinkage are table rules only; no gate, runner, shot, clamp or weld-line rule; `mold make` and **Make mold** refuse it; AMCP 706-312 (1975) at the issue's pages, read by the first review"
---

## CamCraftLabs#618 - Rotational molding as a process of the mold check

**Decided.** A new process row `rotational` in `data/mold/processes.json` (HDPE and LDPE) with
nine new rules in `data/mold/rules.json`, all from one new source, AMCP 706-312, Engineering
Design Handbook: Rotational Molding of Plastic Powders (US Army Materiel Command, 1975), at the
pages that the issue gives. `mold check --process rotational` (CLI, MCP, plugin dialog, web page)
checks the part's outside skin:

- ROTO-CORNER: a sharp edge, or a cylinder face that does not go round, under 3/16 in (4.8 mm),
  convex or concave.
- ROTO-ANGLE: an outside corner (a sharp convex edge, or a convex round under 175 deg) narrower
  than 90 deg.
- ROTO-WALL: a face whose wall measure is under 0.05 in (1.3 mm), will fail.
- ROTO-PASSAGE: where the wall has the part's hollow behind it, the span from the outside skin to
  the outside skin (the inside of the mold) under 4 x the nominal wall, by the median of each
  face's samples, will fail.
- ROTO-BOSS: a boss of the outside skin whose wall (radius less any hole on its axis) is over 1.5
  x the nominal wall, will fail.
- ROTO-PANEL: a note for a flat face of the outside skin more than 250 mm across in every
  direction.
- MOLD-UNDERCUT, MOLD-STRIP, MOLD-SIDE-ACTION, MOLD-DRAFT and MOLD-DRAFT-TEXTURE as for injection,
  on the outside skin only.

ROTO-TAPER, ROTO-THREAD and ROTO-SHRINK are rules of the table (and values of the row) that the
part check does not run yet. No gate, runner, sprue, shot, clamp, flow or weld-line rule is listed
for the process, and the check gives no hints. `mold make`, `mold::make::make` and the plugin's
**Make mold** refuse the process with one message (`mold::rotational::MAKE_REFUSED`).

**Why.** The issue asks for exactly these checks and for the reuse of the undercut, draft and wall
measures. A rotational part is hollow and its inside is formed by the powder, not by a mold, so a
check of the whole part would see every inside face as an undercut and every inside corner as
sharp. The outside skin is the set of faces joined (by an edge or a shared mesh point) to the face
with the part's highest point along X (`mold::rotational_skin`). That is exact for a closed hollow
part, whose two skins do not touch. An open part (a bin, an open case, a tank with a filler
opening, a part cut open after molding) has one skin, joined at its rim. For such a part, each
wall measure (a sample ray that meets a face looking back, as for the wall rules) pairs a face
with the face across its wall. Each face gets a score from 0 to 2 from up to three of its points:
the share of nine rays (the normal and eight at 60 degrees around it) that leave the part, plus
the share of points that are not in a hollow. A point is in a hollow when, in each of eight
directions along its plane, some surface point of the part rises more than 0.5 mm above that
plane. A face whose score is at least 0.5 below the score of the face across its wall, both in
the joined skin, is a seed of the powder side. The side spreads from the seeds to each neighbour
(by an edge or a shared mesh point) that scores lower than the face across its own wall, unless
that neighbour, or the face across it, is the face across an inside face. So one skin gets one
side up to the rim: the review of `8c8e77c3` found a single corner round of a tray, 25 or 45 mm
deep, a little under the 0.5 margin when chosen on its own, and so a false MOLD-UNDERCUT. The
powder side is left out when its faces are at least a quarter of the joined skin's area. The mold surrounds the part, so its side of each wall is the open one and is not in
a hollow. The inside walls of a deep bin see mostly wall. The floor of a shallow bin or tray is
about as open as the outside bottom, but its rim rises above it all around, so it is in a
hollow; without that test the review of `ec384c24` found a 400 x 300 bin up to 80 mm deep
checked with both skins outside. The two faces of a solid fin or web score about the same; a
plate with a boss on one side has a boss beside it, not all around it; and a bore or pocket of a
solid part is far under a quarter of the area: such a part stays all outside skin. A closed void
of an open part (a hollow boss or handle) is not joined to its skin and is left out, as the inside
skin of a closed part. Rays, 60 degrees, 0.5 mm, eight directions, 0.5 and a quarter are our own
choices. Limit: a tray so shallow and wide that its floor is no more than 0.5 mm below its rim,
or a bin whose outside skin is itself in a hollow (an open part with a deep recess outside) can
still be read with the wrong side; the tests pin the bin at every 5 mm from 25 to 80 mm deep and
at 122 and 190 mm, each with a flat, a sunk and two domed bottoms. The passage is
measured from skin to skin because the powder bridges the mold, not the wall; a span with no
hollow behind the wall (a solid web, a kiss-off, a part of one skin) is left out, so a plain wall
is never reported as a passage.

**Our own numbers.** The source gives no size for a flat panel: 250 mm across in every direction
is our own choice, so that a 400 x 300 mm face is noted and the 200 mm high sides of the issue's
box are not. The source names 45 and 75 degree corners as rarely filling: reading that as "under
90 degrees" is our own. The source says that solid bosses cannot be molded but gives no measure:
1.5 x the nominal wall is our own line between a hollow boss (about one wall) and a solid one. A
convex round over 175 degrees is a fin's rounded end, not a corner (our own). Each is said in the
rule's text.

**Sources.** The pages (1-3, 2-7, 5-7, 6-1, 6-3, 6-4) are the ones the issue gives. The first
review of the PR (head 73bdc469) read the handbook at each cited page and found each correct, so
`source_checked` holds; the inserts of ROTO-BOSS are on p. 6-1, now cited beside p. 1-3. The facts
are in our own words; the handbook's year (1975) is in the source line.

**Tests.** `crates/mold/tests/rotational.rs` builds the issue's closed hollow box (400 x 300 x 200
mm, 4 mm wall) as B-rep facts in the test (`tests/roto_shapes`): with R2 corners, a hollow rib 10
mm wide and a flat top it gives ROTO-CORNER, ROTO-PASSAGE (10 mm across) and two ROTO-PANEL notes;
with R8 corners, a 20 mm rib and a domed top (and bottom) it gives no ROTO-* finding. Its square
sides still get MOLD-DRAFT, reused unchanged: the issue's box gives no draft. A boss part gives
ROTO-BOSS; `mold make` is refused in the library, the CLI and the plugin.
`crates/mold/tests/rotational_open.rs` joins the box's two skins by one edge (the same findings
as the closed box), cuts the box open at the top as a bin joined at its rim (its outside skin is
exactly the faces checked; R2 corners and a 10 mm rib still fail, nothing inside is an undercut),
makes that bin shallow (every 5 mm from 25 to 80 mm deep, and 122 mm, with bottoms flat, sunk 3 mm
and domed 5 and 10 mm: the same outside skin at each; at 25, 45 and 80 mm with a flat bottom the
whole check gives no undercut or corner finding), puts a closed void in its floor (the outside
skin is unchanged), and keeps the solid boss part (a plate with a boss) all outside skin. The plugin's panel and reply name the process
that was checked (`process` of `mold::Check`).

**Dropped.** A check of the whole part (inside skin included): every inside face would be an
undercut. A measure of corner radius on sphere and torus faces: the reader gives those no radius.
A check of the taper of deep ribs, double walls and handles: the part check does not find those
features yet. A panel limit as a multiple of the wall: the source gives none either, and an
absolute size is easier to read.

**Cost to change.** The limits are numbers in `rules.json` (`radius_min_in`, `included_min_deg`,
`wall_min_in`, `width_ratio`, `solid_ratio`, `span_max_mm`). Another rotational material is a row
of `materials.json` added to the process's `materials`, but these limits are for polyethylene: the
handbook reports that impact styrene and ABS did not fill even its widest test corners (p. 2-7),
so a material that is not PE needs its own limits checked first. The open-part test is in
`rotational_skin.rs` (`TILT_DEG`, `MARGIN`, `SKIN_SHARE`).
