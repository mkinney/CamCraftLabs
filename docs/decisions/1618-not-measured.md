---
issue: 1618
summary: "What a check met and could not measure is a list of sentences, not_measured, in the analysis and in the reply of rate: no finding and no points, but the part is not ready; beside a hole only a proven small edge break is left out"
---

<!-- provenance: decision record for CamCraftLabs#1618; our own text. -->
## CamCraftLabs#1618 - What a check could not measure

**Decided.**

- *The data format.* `Analysis.not_measured` is a list of whole sentences, each with the place and the reason; in the
  JSON of the command line it is left out when it is empty. The reply of the plugin's `rate` always has `not_measured`,
  empty when everything was measured (`docs/schemas/machinability-plugin/rate.schema.json`). A new field does not raise
  `reply_format`.
- *No finding.* Such a sentence has no rule id and no severity and takes no points. In the panel it is one of the
  reasons for "Not ready: check incomplete", as the checks that could not run already are.
- *Only what was met.* The list names a wall that was seen and could not be measured well enough, not every face of a
  kind that the check does not know. MACH-HOLE-EDGE is the first check that fills it.
- *Empty beside an unread face.* When a face of the file could not be read, no such sentence stands, as no finding of
  this check does: MACH-FACE-UNREAD names the check as not judged (docs/decisions/1630-unread-face.md).

**Why.** A part with a wall of 0.50 mm got "No problems found." and nothing else. An agent or a person takes that for a
checked part. A number from the mesh can be off by 0.1 mm, so it is said as "about" and not judged against the limit.

**Dropped.** A finding for an unmeasured wall: it would take points for a wall that may be thick enough. A field that
is there only when it has something to say, in the reply to an agent: a missing field does not show that the plugin
looks for this at all.

**Cost to change.** Another check adds its sentence to the list, with one text in each language. To give an agent the
face and the web as numbers, a second field can stand beside this one.

## CamCraftLabs#1618 - What is left out beside a hole

**Decided.** A face or a place beside a hole is left out of the least wall only when it is proven to be a small edge
break, when it is the hole's own mouth or end, when the way to it is no wall (it does not go through material from the
one hole into the other), or when another check tells the same wall. When a step of a proof fails, the face is measured.
Every other wall is meant to be measured, or to be said as "Wall not measured" with the place. That does not hold yet
in two places. For a leaning drilling that rises to the step of a counterbore the number can be too large, and near the
limit nothing is said (CamCraftLabs#1664). Beside a countersink in a face that slopes about 0.8 degrees or more the number can
be too large, or nothing is said, also for a wall far under the limit (CamCraftLabs#1698). The other known gaps are
under "What can still be missed".

*For one part of the hole only* (`hole_mouth.rs`). What is left out is left out for the part of the hole that it belongs
to: the part that comes out at that mouth, or that ends at that floor. A wider part of the same hole behind it is
measured: a counterbore or a cone from the far side, under a level, sloping or conical face. A place of the face counts
for that part when the part is as near to it as the mouth is, or nearer. So a countersink is no wall at its own mouth,
and a chamfer at the far mouth of a hole through a thin sheet is none either.

*The edge break* (`hole_break.rs`). All of these have to hold:

1. It is no more than 2.5 mm along the hole and across it, and leans 29 degrees or more from the hole. A wall with
   draft leans less.
2. At one end it meets only flat faces that are square to the hole, or nearly (70 degrees or more).
3. At its other end it meets only sides that lean less than it does, with an outside corner between them. These sides
   go on along the hole, *beyond* the face and not beside it, for at least as far as the face is deep.
4. The hole comes out at that flat face, or at a piece of it in the same plane. For a hole that ends before it, and for
   a wider part behind the mouth, the face is a side.
5. Where the hole is nearest to it, a ray across from the hole meets such a side just beyond the face, and again as far
   beyond it as the face is deep.

The size: GOST 10948-64, section 2, gives one series of sizes for rounds and chamfers
(<https://meganorm.ru/Data2/1/4294839/4294839972.htm>). Its first row has ... 1.0, 1.6, 2.5, 4.0, 6.0 ... mm, and 45
degrees is the normal angle. 2.5 is the last one before sizes that take a good part of a wall away. In the STEP files
of this repository 133 of 135 outside rounds (one per size and file) are 2.0 mm or less, and the other two are 3.0. The
limit of 29 degrees keeps a chamfer of 30. A larger chamfer is measured: that can give a finding that a person would
not make, and no silence.

*"Another rule tells it" is looked up, never assumed.* A face is left out for that reason only when the finding is
there: the check asks the list of the walls that are told (`Told` in `hole_pair.rs`), or the findings of the other rule.
The kind of the face (a floor, a step, a flat wall of a slot) proves nothing. This was wrong once: each floor and step
was left out because `between` measures it, `between` gave up where the two holes meet, and the wall between a drilling
and the step of a counterbore over it was silent.

*Every place where something is left out, and why it may be silent.*

| place in the code | what is left out | why |
|---|---|---|
| `hole_wall.rs` `beside`, the boxes | a face farther than 3.9 times `min_wall` (the way across at 75 degrees) | its wall is over the limit |
| `beside`, own faces | the walls, floors and flat steps of the hole itself | the check does not look for a wall between two parts of one hole, see below |
| `beside`, `counts` | for a hole, the walls of other holes | `between` measures each pair of holes and tells its least wall |
| `beside`, `counts` | for a cut (the end of a slot, a hole through a round bar), the walls of a hole or of a cut before it | only when a finding or a "not measured" about these two is there, or for the part of the wall where the two meet. A hole has one finding: when that names another side, the cut tells the wall between the two |
| `beside`, a flat face from 45 degrees on that the hole opens on | that face, for the part that comes out there and the parts no wider than that | it is their mouth: there the wall runs out to nothing by design |
| `hole_mouth.rs` `nearer` | for a wider part, the places of that face that are nearer to the mouth | the same |
| `runs_out` | the edge of a bore that goes on into the part that comes out in a steeper flat face | the two are one wall, which is measured as `skin` does |
| `come_out_at` | a flat face exactly in the plane of that mouth, looking the same way, for the same part | the same mouth, which the file has in two pieces |
| `told_as_floor` | a flat face under a flat end or a flat step, for the parts that end there | only when MACH-THIN-WALL has a finding with these two faces |
| `nearest_side` | a flat end or a step of another hole | only when a finding tells a wall between these two holes that is as thin or thinner. The note on the edge distance is never left out for this: no other rule gives it |
| `hole_edge.rs` `one_side` | the note on the edge distance, when the same hole has a finding for a thin wall | only when that wall is to the same face, or to one next to it that goes on from it (a chamfer or a round and its side; two flat faces with less than 75 degrees between them). The note to another side stays |
| `breaks_edge` | a small edge break, for the part that comes out beside it | proven, see above; the side beyond it is measured |
| `skin` | the wall near the mouth in a leaning or round face | the wall counts at its thickest inside place and at every end that is not this mouth |
| `goes_on` | an end of one part of the hole where the next part starts with the same radius | the next part has that wall |
| `is_closed` | nothing: it says at which ends no mouth is ahead | a floor, a step, a drill point, a cone step and a tip are such ends, and all walls ahead count there |
| `thinnest` | a face that is not there, or is hidden | the face in front of it is nearer, and is measured |
| `search`, hidden pieces | a piece of a face that no straight way through material reaches, after four cuts in four | the same. A visible place smaller than 1/16 of a triangle of the mesh can be missed. This is perhaps also why a wall beside a countersink in a sloping face is missed (a guess, CamCraftLabs#1698) |
| `search`, no way between the two | a face next to the hole | it is where the hole opens. A face that is *not* next to it is said to be not measured (`touches`) |
| `MIN_DEPTH` | a piece that shares less than 0.001 mm of depth | noise of the model |
| `told_by_the_flat` | the wall where a slot's end goes over into its flat wall | only when MACH-THIN-WALL has a finding with that flat wall and the side. It takes the middle value over a face: a side beside a small part of the flat wall gives none, and then the end of the slot tells the wall |
| `between_ends` | the floor between two flat ends in line | only when MACH-THIN-WALL has a finding with both |
| `square_parts` | the way square to the side, for a round across the hole and the rim of a countersink. A face that is measured on its mesh is round when its lean changes by more than 15 degrees | the shortest way is measured there |
| `between` | two plain parallel bores | the distance of the axes gives the wall exactly |
| `between`, `meets` | where two holes meet, the part of the wall in which the other one comes out; all other parts, a step or a cone over the drilling, are measured, but for a drilling that rises to the step see below | there the material runs out to nothing |
| `is_within` | a way between two holes that does not come out of the one, through material on all its sides, and go on into the other. A way that lies in a surface, with the open on one side, counts when there is material on all sides 0.05 mm beside it, and both holes are there just under that surface, 0.0001 to 0.05 mm deep, within 0.1 mm past its ends | it is no wall: the way along the floor or the step of a wide hole, from a small hole in it to the wall that stands on it, has the open over it, and under the floor the wide hole is not there. The land between two countersinks or two rounded mouths is a wall: under it both go on. A round or a blunt cone goes down slowly from its rim, so the hole is asked for just under the surface, not 0.05 mm deep: there a round of 1 mm is 0.31 mm farther back, and a land had no word. A mouth that is less than 0.0001 mm deep at 0.1 mm from its rim (a round of more than 50 mm, a cone of more than 179.8 degrees) is taken for flat |
| `is_flat_nearer` | a way to the wall of a hole that stands on a flat end or step, when that flat is nearer to the other hole than the way is long | the flat and the wall on it, with a round between them or not, are one convex body, with no thinnest place at the wall. The flat is measured itself, or the other hole opens on it |
| `ends_past` | the drill point, ball or round with which that part narrows down to its end | the two are one convex body, as each bore of the other hole is: from the place where they meet the material between them only gets thicker |
| `is_open_before` | a place on a hole that is met, when the straight way to it comes out in the shared wall first or runs along the face | there is the open of the hole before it, no material: the step under a drilling into the wide part |
| `hole_kinds.rs` `cuts` | an arc under 20 degrees; a pocket corner that goes over into flat walls at both ends | it is no hole, and this check is about holes. MACH-THIN-WALL looks at the flat walls of a pocket; a thin place at the round corner alone is told by no rule |
| `hole_edge.rs` `news` | a wall of a tube that is not thinner than told | MACH-THIN-CYL-WALL has that finding |
| folds | faces of MACH-CLOSED-FOLD | that finding names them |

*What can still be missed*, so that nobody takes the list for more than it is: the wall between a leaning drilling that
rises to the step of a counterbore and that step, where the number can be too large, and near the limit nothing is said
(CamCraftLabs#1664; a level one and one that falls to the bore are measured). The wall between a countersink in a face
that slopes about 0.8 degrees or more and a side, or a second such countersink (CamCraftLabs#1698): with slopes of 2 to 20
degrees and walls of 0.30 to 0.80 mm, all 36 pairs were silent, and beside a flat side a wall of 0.30 mm was told as
0.41 to 0.97 mm or not at all. Counterbores in the same faces are measured. A thin place at the round corner of a
pocket, and a place smaller than 1/16 of a triangle of the mesh, see the table. A hole whose own wall is a free surface
or a cone with no axis to be found is not seen as a hole; the wall between two parts of one hole, for example a flat step
just under a countersink, is not looked for. At a mouth the sharp lip between the face and a cone from the far side
counts where it is as far from the mouth as from the cone: for a land of 0.40 mm that is 0.97 mm at a cone of 90
degrees, and over 1 mm, so nothing, at a more pointed one. A wall under 0.1 mm at a small step of a cross hole near the
skin of a bar can be told with a larger number (1 of 3,000 random bars: 0.07 told as 0.31).

**Why.** Two rules in a row left faces out because they looked like chamfers, or because the bore ended in a cone, and
both hid thin walls that an earlier version had found. A silent thin wall breaks a part. A finding too many costs a look.

**Dropped.** "No more than half as deep as the hole or the side" as the size of an edge break: a drafted wall of 10 mm
passed it. A share of `min_wall` as the size: the setting is about walls and says nothing about chamfers. Saying "not
measured" for each piece that is hidden: every part with a pocket would get it.

**Cost to change.** The two numbers are `LARGEST` and `LEANS` in `hole_break.rs`. The random parts of
`hole_walls_random.rs` have the same limit written down once more, on purpose, in `holerandom/mod.rs`.
