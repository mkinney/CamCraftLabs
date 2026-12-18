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
with the part's highest point along X; a part of one skin is all outside skin. The passage is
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

**Sources.** The pages (1-3, 2-7, 5-7, 6-1, 6-3, 6-4) are the ones the issue gives; this PR did not
re-read the handbook. The rules are marked `source_checked` on the issue's citation, as the source
check of the table requires for a book; a reviewer with the handbook should confirm the pages.
The facts are in our own words; the handbook's year (1975) is in the source line.

**Tests.** `crates/mold/tests/rotational.rs` builds the issue's closed hollow box (400 x 300 x 200
mm, 4 mm wall) as B-rep facts in the test (`tests/roto_shapes`): with R2 corners, a hollow rib 10
mm wide and a flat top it gives ROTO-CORNER, ROTO-PASSAGE (10 mm across) and two ROTO-PANEL notes;
with R8 corners, a 20 mm rib and a domed top (and bottom) it gives no ROTO-* finding. Its square
sides still get MOLD-DRAFT, reused unchanged: the issue's box gives no draft. A boss part gives
ROTO-BOSS; `mold make` is refused in the library, the CLI and the plugin.

**Dropped.** A check of the whole part (inside skin included): every inside face would be an
undercut. A measure of corner radius on sphere and torus faces: the reader gives those no radius.
A check of the taper of deep ribs, double walls and handles: the part check does not find those
features yet. A panel limit as a multiple of the wall: the source gives none either, and an
absolute size is easier to read.

**Cost to change.** The limits are numbers in `rules.json` (`radius_min_in`, `included_min_deg`,
`wall_min_in`, `width_ratio`, `solid_ratio`, `span_min_mm`). Another rotational material is a row
of `materials.json` added to the process's `materials`.
