---
issue: 1062
summary: "MOLD-WALL-UNIFORM tries every divisor of the numbers of copies of a step's faces, three or more, the largest first, instead of only their greatest common divisor, so arms of two thicknesses in turn give one row per thickness with the faces of all its arms"
---

## CamCraftLabs#1062 - equal wall steps on every second arm keep a row each

Refs CamCraftLabs#1062, found in the review of CamCraftLabs#977. The files the issue names
(`counts()` in `crates/mold/src/ring.rs`, now in `crates/mold/src/copies.rs`; the helpers of
`crates/mold/tests/wall_step_worst.rs`) come from CamCraftLabs#977 and CamCraftLabs#1059, which
merged into `main` before this branch.

**Decided.** `counts()` now gives every divisor of the numbers of copies of the two faces of a
step, three or more, the largest first, in place of only their greatest common divisor: the common
divisors of the two rings when both faces repeat, and the divisors of the one ring when the other
face is alone. The turns are still tried from the largest down, and the first number of turns on
which the step is the same on every copy wins, so a part whose steps repeat at the largest number
keeps its rows exactly as before. The branch for two faces that are both alone (a floor and the
like) is unchanged: it tries 36 turns and the numbers of copies the part has.

The copy machinery moved with it. `counts()` and the functions around it (`middles`, `copies`,
`wall_at`, `divisor`, `on_every_copy` and their constants) are now in a new `copies` module: they
are the search for the copies of a face and the turns a step can have, apart from the grouping of
the rows, and `ring.rs` at 424 lines was over the 400-line limit of the repository.

**Why.** With ten arms of two thicknesses in turn, the two faces of the step (the top face and the
flat face under it) have the same shape on all ten arms, so both rings are 10 and the greatest
common divisor is 10; the step is not the same on every arm, so 10 fails and no smaller pattern is
tried: the issue's part gave 6 rows, five of them one step each. The divisors of 10 include 5, and
on every second arm the step is the same, so the part gives 2 rows of 5 places every 72 degrees,
each with the faces of all five of its arms (`ten_arms_of_two_thicknesses_give_a_row_each`). The
fluted cup still tries 16 first and keeps its 4 rows; trying a smaller number can only merge steps
that are the same on every copy, never drop a step, because a step that fails every number stays
in the rows of the places, as before.

**Dropped.** Only the divisors of the greatest common divisor of the two rings is what the code
already tried; every divisor of each ring on its own was not taken, because a number of turns that
does not divide a ring's length cannot put that face on a copy (`copy` falls back to the face
itself, and the wall at the turned point is then on another face), so it can never pass
`on_every_copy`. Raising the limit from three to a larger number was not taken: the issue asks for
every divisor of three or more, and three is the smallest pattern that is a pattern at all.

**Cost to change.** The candidate list lives in one function; a different limit or order is a
change of that function and of its unit test. A part that needs a pattern the divisors do not give
would need the search widened again, as this issue widened it from the greatest common divisor.
