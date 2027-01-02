---
issue: 1712
summary: "never-crash harness: the contour targets skip a cutter of more than 100 m (up to 2e12 mm, where CamCraft refuses it), and the `region_ops` fuzz target allows 120 s for one input, not 30 s"
---

## CamCraftLabs#1712 - never-crash: how wide the cutter of a contour may be

**Decided.** `contour_gen` and `contour_gen_strict` skip a cutter diameter of more than 100 000 mm and less than 2e12 mm. From there on the radius is past CamCraft's coordinate limit and CamCraft refuses the job at once, so those are still run, and so are infinite and NaN diameters. The `region_ops` fuzz target allows 120 s for one input.

**Why.** The nightly run was red for a contour with a cutter of 1e9 mm round a 0.25 mm triangle. It is slow and not a hang: a release build finishes it in 89 s. The centre of the cutter runs on arcs of half its diameter, and CamCraft makes them of chords within 0.005 mm, so the size of the cutter decides how many points the ring has. The too-big filter reads only the region. A cutter of 100 m takes 0.2 to 0.5 s with the same shape. The same nightly run had a `region_ops` input (a round offset of 1e9 mm) at 23 s of its 30 s.

**What gets weaker.** A hang or a wrong path that needs a cutter of more than 100 m is not found. A `region_ops` input that takes 30 to 120 s in the fuzz build is no longer a finding.

**Dropped.** Only a longer limit: one such input would use up a large part of the 300 s that the target has. A bound on the lead: a lead of 1e9 mm with a 10 mm cutter takes a millisecond on that shape.

**Cost to change.** Low. One number in `size.rs` and one in `run.sh`.
