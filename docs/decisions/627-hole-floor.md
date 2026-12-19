---
issue: 627
summary: "Blind-hole floors sampled along the pull: costly below 0.2 diameter, note below nominal wall, MOLD-WALL below the resin minimum; DSM Design Guide p. 18; first material exit and hole/floor/opposite face marks"
---

## CamCraftLabs#627 - Blind-hole floors

**Decided.** Round holes along either sign of the pull get a sampled axial floor
measure. The detector follows closing faces, including floor blends, within the
hole radius. A counterbore shoulder that leads to a smaller cylindrical bore is
left to that bore. The first material exit is used, including a sloping opposite
surface or drafted boss wall; separated solid layers are never added together.
An exit needs a positive outward normal along the ray, without a draft-angle
cutoff. A missing hit or unusable exit skips that sample, preserving the other
valid samples; if none remain, no floor measure is emitted. Hole, closing faces
and sampled opposite faces are marked in the shared CLI, page and plugin report.

**Why.** DSM, *Design Guide: Performance and Value with Engineering Plastics*,
printed p. 18 (PDF p. 20), figure 38, recommends a floor exceeding one fifth of
the hole diameter, a uniform wall and rounded internal corners. That page was
read as text and its figure opened in this work, from this
[public copy](https://www.hankyan.com/design%20guide%20with%20engineering%20plastics%20by%20DSM.pdf).
The original anonymous 2007 source named in the issue was not read or cited.
Our classification follows the issue: below 0.2 D is costly; equality clears
that level; below the measured nominal wall is a note. The severities and the
nominal-wall threshold are our choices. A floor below the resin's minimum wall
uses MOLD-WALL, merged with an existing failing wall finding when present.
Existing corner detection handles the floor's internal corner.

**Dropped.** Bounding-box subtraction can count air or miss a local thin area.
Using only the hole centre misses a sloping opposite face. Adding a second
floor-rule finding below the resin minimum duplicates MOLD-WALL. This check
does not promise a minimum over an exact solid: it uses the supplied mesh and
surface samples (spacing no larger than one quarter of the hole radius), and
small local features can be missed. Cross-pull holes belong to side-action work.
No automatic model edit or machine output is added. No new dependency.

**Cost to change.** The new rule id and diameter-ratio limit join the existing
rule-table format. Consumers accept the same finding and mark schemas. Changing
the measurement or severity thresholds requires updating the issue fixtures and
CLI/web/plugin regressions. Existing parsed rule entries keep their values.
