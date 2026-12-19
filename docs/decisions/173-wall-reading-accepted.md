---
issue: 173
summary: "the \"wall\" of run sheet program 10 is the thickness between the pocket and the stock edge, nominal 0.300 in per side (the owner's answer, 2026-12-11); the run sheet already says so"
---

## CamCraftLabs#173 - the "wall" of run sheet program 10 is the pocket-to-stock-edge thickness

Refs CamCraftLabs#173, CamCraftLabs#172.
[173-run-sheet-measurement-slots.md](173-run-sheet-measurement-slots.md) left one question
open: what the word "wall" in the header of program 10 means. The owner answered it on
2026-12-11 ([comment](https://github.com/mkinney/CamCraftLabs/issues/173#issuecomment-7643994228)).

**Decided.** The wall is the thickness between the pocket and the stock edge, nominal
0.300 in per side. Blank 10 of `lane/nc-sim-machine/RUN-SHEET.md` already words it that way,
so the run sheet and the program do not change.

**Why.** The owner has no preference and takes the reading that the draft of PR #402
recommended: it is the one measurable reading distinct from pocket X, pocket Y and depth,
and calipers measure it directly.

**Dropped.** The MF column, the pocket source and their tests, which this PR carried at
first: PR #473 put them on `main`, and [174-mf-serial-prefix.md](174-mf-serial-prefix.md)
records them. Editing 173-run-sheet-measurement-slots.md to close the question there: that
is the file of another PR.

**Cost to change.** Another reading renames or removes the wall slot of blank 10 and the
wall in step 5 of the run sheet; no code changes.
