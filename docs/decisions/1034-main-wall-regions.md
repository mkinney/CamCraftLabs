---
issue: 1034
summary: "Require a ball-filled ray within each main wall region"
---

## CamCraftLabs#1034 - Distinguish main walls from solid lengths

**Decided.** After clustering and the existing area gate, MOLD-WALL-VAR
requires more than 2 % of samples in each region to have an inside ball
diameter at least 90 % of the inward ray length (our own thresholds).
Exact filling rejected ordinary tapered walls; the allowance retains those
walls while excluding the bottle axial length (about 73 %). All existing region samples
remain available for the thickness range and draft allowance.

**Why.** The local half-ray ball threshold accepts a solid block's height and
the bottle's axial length. Neither is evidence of another main wall. The
40 × 10 × 13 mm block reproduces a false 30 % variation. The bottle from
CamCraftLabs#970 reproduces the axial region with the finer sampling of
CamCraftLabs#967. Existing thin and thick floors still need to be measured.

**Dropped.** Tightening every local wall measurement would affect nominal,
thin-wall, rib and step checks beyond this issue. Rejecting each individual
sample would discard edge samples even from genuine wall regions. No manual
or new dependency is used; this is our own geometric criterion.

**Cost to change.** Recheck block, bottle, draft, floors, pads and leaders.
The heuristic can omit a region whose sampled balls do not sufficiently fill rays; it is
not a machine safety guarantee. No output schema changes.

**Fold-in.** Move the region gate and regressions with the mold checker to
CamCraft's DFM tooling, subject to its maintainer's January decision. Draft
CamCraft issue: “Distinguish main wall regions from lengths through solids,”
linking CamCraftLabs#1034. Dependencies remain the existing findings and
machinability crates. The bottle fixture and script are our own Labs artifacts
from PR #1009 at cf224a008ee425eab03b81a8bd31decf42c91622.
