---
issue: 663
summary: "Post checker: warn when Haas G154 omits its P selector"
---

## CamCraftLabs#663 - Haas extended offset selector

**Decided.** Bind the existing word-presence check to Haas NGC mill G154 P,
using the checked-in page-checked requires_word fact from the Haas Mill
Operator's Manual 96-8210, Rev V (2025-12), PDF p. 441. A G154 block
without P produces a warning in the shared library, CLI and browser report.
The selector must occur in that block; a prior P does not satisfy it.

**Why.** The stored fact requires the selector, but the checker previously
reported no missing-word finding. The fact does not establish an alarm,
so the binding warns rather than refusing the program.

**Dropped.** Enforcing the selector's numeric range or resolving parameters.
This change checks presence only. Expression blocks remain explicitly listed
as not evaluated by the existing walker. Other controls gain no binding.

**Cost to change.** One binding entry and its regression tests. No dependency
or schema change. The existing CamCraft fold-in plan in the post-checker
base decision applies to this additional binding.
