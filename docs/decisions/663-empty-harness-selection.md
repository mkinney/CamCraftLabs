---
issue: 663
summary: "Reject an empty normalized comparison selection before building or executing tools"
---

## CamCraftLabs#663 - Refuse an empty comparison selection early

**Decided.** After reserving the fresh output directory and collecting program
paths, the runner refuses an empty selection with status 2 and a diagnostic.
It does not build the checker, execute it, invoke the interpreter lane or write
a comparison report. The reserved directory and empty program list remain.

**Why.** Previously the comparator eventually rejected an empty selection,
but the runner first built the checker and invoked the external interpreter
lane. A failed build or unavailable container could hide the actual problem.
Synthetic subprocess tests verify no tool runs for empty or comment-only lists,
and that a final program path without a newline still runs normally.

**Dropped.** Deferring solely to the comparator wastes work and can obscure
the selection error. Deleting the reserved directory would differ from the
runner's existing preservation of incomplete runs. Whitespace is not trimmed:
spaces and tabs can belong to a program filename.

**Cost to change.** Any new selection syntax must update normalization and
these tests together. No dependency, evidence schema, control rule or GPL
boundary changes. LinuxCNC remains external inside its own container.

**Fold-in.** This runner remains Labs test tooling under the plan in
[the checker decision](663-post-checker.md). A future CamCraft harness can
adopt this selection gate without changing the Rust checker or its API.
