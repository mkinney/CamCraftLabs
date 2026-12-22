---
issue: 961
summary: "Keep silicone reference properties attached to individual grades"
---

## CamCraftLabs#961 - Silicone grade reference data

**Decided.** Add three reference rows to the existing material table for Mold
Star 15 SLOW, 16 FAST and 30. Use the existing cited-value format and source ID,
with a public bulletin URL in the companion reference page and a PDF page in
every value. Retain original units and
nominal points as equal min/max. Document temperature, cure age and test type.
The grade rows are not added to process lists and change no machine output.

**Why.** The family row combines pot lives from different grades. Combining its
shortest pot life with another grade's mechanical data would invent a material.
Smooth-On's Mold Star technical bulletin, PDF p. 1, read 2026-12-22, gives the
individual properties. These are reference facts, not engineering limits.

**Dropped.** Inferring a safe demolding strain from elongation at break,
extrapolating the stress at 100% strain as a linear modulus, and treating the reported
specific gravity as a confirmed liquid density. Neither the table nor this work supports
those inferences. No source text or PDF is committed.

**Cost to change.** Consumers must keep the grade ID and units when importing
these values. Future liquid-density measurements need separate keys. The
remaining families, resin data, geometry and rheology checks and plugin UI are
still open on CamCraftLabs#961.

**Fold-in.** Target CamCraft's material data and mold tooling, with no new
dependencies. Draft CamCraft issue: import grade-specific silicone reference
data and preserve the distinction between reported properties and design
limits; link back to CamCraftLabs#961. The maintainer decides fold-in.
