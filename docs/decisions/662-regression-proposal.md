---
issue: 662
summary: "Proposed public-part and golden approval boundaries for 2D regressions; implementation and owner authentication remain open"
---

## CamCraftLabs#662 - Approval boundary for 2D regression fixtures

**Decided.** Propose owner approval of each part's publication and of every
golden, tied to exact content hashes, before a regression counts. The
[proposal](../test-part-regression-proposal.md) defines separate generation,
dimensional verification and posting checks. Required checks fail when inputs
or checks are absent. Shared-account GitHub activity alone cannot prove human
approval; an owner-controlled authentication mechanism must be specified and
reviewed before approval counts. No fixture schema or implementation is
established yet.

**Why.** CamCraftLabs#662 explicitly requires a proposal first and owner review
of the parts and every golden. Expected output from the same generator can
preserve an existing defect. Private inputs also need a publication decision
before public CI can expose them. Neither review nor consent can be inferred
from local file access. No private inputs were read for this proposal.

**Dropped.** Automatically accepting regenerated output, treating skipped
fixtures as success, or using another CAM product's output as the reference.
Those choices either conceal regressions or violate the clean-room boundary.
External GPL/LGPL checks remain separate programs in containers.

**Cost to change.** Implementation still needs owner-approved parts and
expectations, a reviewed record format and goldens, then a CamCraft issue and
PR under its own rules. Changing approvals or normalization later requires
review of the affected expectations and renewed golden approval. This PR
adds documentation only and leaves CamCraftLabs#662 open.
