---
issue: 1219
summary: "The leaning way out is squared to the flat face at the opening; a board-closed recess or a sealed hollow is no finding; a round end gets no number"
---

## CamCraftLabs#1219 - mold stretch: the leaning way out, the board-closed recess and the round end

**Decided.** Three choices, one per kind of false finding in the audit of CamCraftLabs#1219:

1. A way out that leans by no more than half a degree from a flat face at the opening is squared
   to that face before any cut is taken (`square_to` in `stretch_opening.rs`): the cuts run along
   the face's normal, not along the typed direction. A way out along an axis is typed exactly and
   is used as it is: the side of a part with draft would turn it otherwise.
2. A face holds silicone only where silicone can run to: the empty space in front of it is joined
   to the outside with the board closed (`stretch_space.rs`). The empty space on one side of an
   unbroken surface hangs together, so the surface is parted along the board, and a piece of it
   counts when it is joined to the outside by the surface itself or by a free line of sight. No
   length or width goes into it. A recess that opens only through the opening and a sealed hollow
   are joined to nothing.
3. When no face lies at the opening for the part to stand on - a round end, a sharp edge, or a face
   that leans or falls away more than the docs allow - the tool reports "the stretch is not
   measured" as one costly finding and gives no number. `necks` comes back empty and the JSON
   carries `measured: false`. A face with up to 5 degrees of draft that falls away by no more than
   about 0.12 mm is such a face, as before. Faces where silicone stands between two walls of the
   part, as in a bore, are still named in a finding of their own.

**Why.** The audit reproduced five findings at 27ce64e. Items 1 and 4 (a false "not measured" on
the wall above a ledge, and a narrow groove under a wide disc reading 42.5 % instead of 78.8 %
with a lean of 0.005) were the leaning cuts clipping the ledge as a thin wedge before the first
cut that counts as a neck. Items 2 and 3 (a recess in the base and a sealed hollow, both a costly
finding at the default direction): the part stands on the board, so no silicone gets there. Item 5
(a bar on its side: 33.3 % along -Z and 15,300 % with a lean of 0.002): such a part has nothing to
stand on at the opening.

A finding that is lost is worse than one too many: the tool would say that the mold comes free. So
choice 2 errs to the finding: a gap in the mesh, or a hollow that only a second body closes, counts
as open.

**Dropped.** Choice 2 with a ray of at most 3.5 mm to the side and then away from the board (the
first version of this change): it lost the finding on a box with a hollow and a mouth in the middle
of its top, and no length is right for every part. A fill over a grid of cells: a mouth narrower
than a cell is lost. Reporting the leaned number beside the squared one: two numbers for one part
confuse more than they help. Keeping the number with a warning under choice 3: a number that is
"not to be used" invites use. Squaring the way out at any lean: no flat face justifies it.

**Cost to change.** Choice 1 is a few lines in `stretch` and `square_to`. Choice 2 is one file with
one question, `reaches`. Choice 3 is one branch in `stretch`, one text and one CLI line; `measured`
is a field of the JSON that others can come to depend on.
