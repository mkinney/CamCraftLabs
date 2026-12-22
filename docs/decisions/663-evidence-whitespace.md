---
issue: 663
summary: "Preserve control separators when matching saved post-check evidence"
---

## CamCraftLabs#663 - Checker whitespace in comparison evidence

**Decided.** The saved-report comparator trims Unicode White_Space, matching
the Rust checker's `str::trim`, when indexing source blocks and parsing
interpreter diagnostics. U+001C through U+001F are retained. Canonical-output
recognition excludes those four characters from its whitespace positions.
ASCII case tolerance and unique-source-line matching remain in effect.

**Why.** Python's default `strip` and regular-expression whitespace include
these four characters; Rust's whitespace classification does not. Synthetic
CLI regressions reproduce false line agreement and discarded diagnostics.
Preserving the characters keeps uncertainty visible in `rs274_unlocated`
and retains unmatched checker findings. This is our evidence policy, derived
from our checker implementation, not a control-manual acceptance rule.

**Dropped.** Python's broader trimming merges distinct evidence. Trimming
only ASCII whitespace would break existing Unicode whitespace compatibility.
Rejecting every such character would discard evidence that can be located
exactly without claiming the input is valid G-code.

**Cost to change.** Keep diagnostic trimming, canonical recognition and
source lookup consistent. Recheck the explicit whitespace set if the Rust
checker changes its trimming semantics, and update compatibility regressions.
No report schema, dependency or exit-status change is introduced. Existing
reports are not rewritten; rerun comparisons to apply this policy.

**Fold-in.** Move the standard-library comparator and regressions into
CamCraft test tooling through its normal issue and PR process. No new
dependency; LinuxCNC stays an external program in its own container. Draft
CamCraft issue: "Match checker whitespace without losing control separators
in rs274 comparison evidence", linking this decision and CamCraftLabs#663.
