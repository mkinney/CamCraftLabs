---
issue: 1219
summary: "The leaning way out is squared to the flat face at the opening; a board-closed recess or a sealed hollow is no finding; a round end gets no number"
---

## CamCraftLabs#1219 - mold stretch: the leaning way out, the board-closed recess and the round end

**Decided.** Three choices, one per kind of false finding in the audit of CamCraftLabs#1219:

1. A way out that leans by no more than half a degree from a flat face at the opening is squared
   to that face before any cut is taken (`square_to` in `stretch_opening.rs`, used by `stretch`):
   the cuts run along the face's normal, not along the typed direction.
2. A face holds silicone only where silicone can reach its place: a level way out of the part
   that runs into nothing, straight or with one bend - level for at most 3.5 mm, then away from
   the board (`reaches` in `stretch.rs`, decided once per face). A face whose place lies in a
   recess that opens only through the opening, so the board closes it, or in a sealed hollow the
   part's own material closes, is not a costly finding. The bend is the step in a bore: its way
   out runs level past the step's inner edge, then down the bore to the far end.
3. When no flat face at the opening stands square to the way out - a round end, a sharp edge, or
   a lean beyond half a degree - the tool reports "the stretch is not measured" as one costly
   finding and gives no number: `necks` and `not_measured` come back empty and the JSON carries
   `square: false`.

**Why.** The audit reproduced five findings at 27ce64e. Items 1 and 4 (a false "not measured" on
the wall above a ledge, and a narrow groove under a wide disc reading 42.5 % instead of 78.8 %
with a lean of 0.005) were the leaning cuts clipping the ledge as a thin wedge before the first
cut that counts as a neck. The docs already promised that a lean of up to about half a degree is
taken as square, but only the face classification honoured it; choice 1 makes the promise real for
the cuts, and both answers become the straight ones. Items 2 and 3 (a recess in the base and a
sealed hollow, both a costly finding at the default direction): the part stands on the board, so
the board closes a recess that opens only through the opening, and no silicone gets into a sealed
hollow; choice 2 stops both. Item 5 (a bar on its side: 33.3 % along -Z and 15,300 % with a lean
of 0.002): such a part has no face to stand on at the opening, so choice 3 says so and gives no
number, as the audit asked. The existing findings stay: the side hole of the housing and the rib
of `gusset_wall` are still "not measured" (their places are reachable, and their tests pass), and
every example part keeps its answer.

**Dropped.** Reporting the leaned number beside the squared one: two numbers for one part confuse
more than they help, and the docs take the lean as square, so there is one answer. A flood-fill of
the mesh for choice 2: the ray test over the 180 level ways, with one bend of at most 3.5 mm, is
enough for the shapes at hand, costs nothing where no face is flagged (decided once per face), and
keeps every finding the tests of CamCraftLabs#961 and #970 already give. A bend longer than 3.5 mm
would be missed - such a winding duct is rare, and the tool is a heuristic anyway. Keeping the
number with a warning under choice 3: the audit asked for no number, and a number that is "not to
be used" invites use. Squaring the way out at any lean (not only within half a degree): a lean
beyond the tolerance tilts the cuts across the part in a way no flat face justifies, so the tool
refuses instead (test `a_lean_beyond_half_a_degree_gets_no_number`).

**Cost to change.** Choice 1 is a few lines in `stretch` and `square_to`; a later change could
report the leaned answer as a secondary number. Choice 2 is one ray test per flagged face; a
flood-fill would replace it if a winding duct ever holds silicone, and the 3.5 mm bend could grow
with it. Choice 3 is one branch in `stretch`, one text and one CLI line; the `square` field of the
JSON stays for a consumer that wants the numbers anyway.
