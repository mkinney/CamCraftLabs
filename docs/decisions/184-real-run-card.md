---
issue: 184
summary: "the real-run set's first card: CamCraft #6490 at head `d58c37aac0e` recorded end to end and committed as a fixture (a real render pair, cl-check ran and passed, `accept` holds it, `REAL_RUN_REQUIRE_CARDS=1` accepts it); the pick rule gains the post-only lesson (CamCraft #6510 recorded and refused: a post-text change leaves the simulated renders byte-identical, no `images/` pair); the look in the terminals stays a human step"
---

## CamCraftLabs#184 - the real-run set's first card: CamCraft #6490 recorded and committed, and the post-only pick rule

**Decided.** The real-run set commits its first card: CamCraft PR #6490 at
head `d58c37aac0e556a65242879247e904585c1a7ba7`, recorded end to end with
`record-real-run.sh` with the render step and the cl-check step on (this
run's own container set, `REAL_RUN_SUFFIX=-q184`, local docker), under
`crates/review-tui/tests/fixtures/real-run/pr-6490/<head>/`, and held to
`accept` by `tests/real_run.rs` with `REAL_RUN_REQUIRE_CARDS=1` ("1 real-run
card(s) accepted"). The card shows the two CamCraftLabs#135 items working on
a real waiting PR: its posted `3d/rest` program changes at the head - a real
geometry change, the 3D Pocket descent fix the writer added after the first
pass - the cl-check entry ran and passed on the changed case, and its render
pair is a real picture, not the blank stand-in. The pick rule gains the
post-only lesson: a change must move the simulated stock, not only the
posted text, because the renders are simulated from the case's CL stream and
not from the post text; CamCraft #6510, recorded end to end in the same run,
is that shape (42 post-text-only changes, every render byte-identical,
`accept` refuses "no CamCraft render pair (images/)"), and its card is not
committed. The look in kitty, WezTerm and iTerm2 stays with a person: the
run's machine has iTerm2 but no screen-recording permission, and no kitty
and no WezTerm, so the README table of the set stays open, to be filled by
the person who looked.

**Why.** The Done means of CamCraftLabs#184 needs the CamCraftLabs#135 items
"real images" and "cl-check runs in the card" seen working on real pull
requests, and the cards committed as fixtures in this repository. PR #327
(merged) left exactly one item: one recording of a waiting PR whose posted
program of `3d/rough-finish` or `3d/rest` changes at the head. CamCraft
#6490 is that PR as of 2026-12-11 - OPEN, not a draft, `clean-head` (a clean
counted review at this head; it waits for an outside audit or the human
merge, per its last comment of 2026-12-11) - and its head moved since the
first pass: the writer added the descent fix and regenerated `3d/rest`, so
the first pass's stale-artifact finding no longer holds at this head, and
the `rest.nc` the head commits is the one its head posts (re-checked after
the run). The run's collected outputs, not the committed files, decide (the
#5947/#6046 lesson): class B, 485 outputs, 484 identical, 1 changed -
`examples/catalog/3d/rest/rest.nc` (+34 -28); one render pair is a real
picture (`01-3D_Pocket_D12`, before and after); cl-check passed (1 case, NC
and CL drop-cutter, 0 findings, 0 errors); nc-lint passed; the formula
checks passed (the 2 functions that differ at the head also differ at the
base and none is worse). CamCraft #6510 - the first candidate #327 named -
was recorded in the same run and refused by `accept` for a reason that is
now the pick rule: all 42 of its changed programs are post text only (the
fanuc G43-Z word its `fanuc.cps` fix writes), the CL stream does not move,
so no render pair exists. Recording it was still worth the run: the refusal
is the evidence for the refined rule, and the run posted exactly what it
committed (no stale artifact, unlike the #5947/#6046 finding it flags for
the owner).

**Dropped.** Committing #6510's refused card: it fails `accept` ("no
CamCraft render pair (images/)"), a card that fails is not a fixture, and
the refusal stays in the run's scratch with the lesson in the set's README
and the pick rule above. Relaxing `accept` to take a post-only or a
rotary-only card: the Done means say "real images", and `accept` is the
suite's own hold; changing it is the maintainer's call (the #327 decision
file already dropped this for rotary). Re-probing #5947 and #6046 in this
run: #6046 merged during the pass (`8e4e7b6f06b`) and is no longer waiting,
and #5947's head moved to `d9b09462b4d` after the second pass's probe, so
that probe is stale - the README names #5947 the next candidate (re-probe or
record before trusting the old finding) rather than re-probing it here; the
Done means is met without it. Filling the terminal look table by proxy: no
kitty and no WezTerm on the machine, and `screencapture` refuses ("could not
create image from display"); the table is a human record, and the escape
bytes stay pinned by the review-tui tests (CamCraftLabs#182).

**Cost to change.** When another waiting PR meets the rule, one
`record-real-run.sh` run records its card and the suite holds it; no code
change is needed. If #6490's head moves before its merge, the committed card
is a snapshot at `d58c37aac0e` - that is the set's nature, evidence for a
head that waits - and a re-recording replaces the card at the new head. If
the maintainer ever wants a post-only or rotary-only card, the change is in
`accept` and in the first paragraph above, and the "real images" item would
then be seen working only on the 3D cases.
