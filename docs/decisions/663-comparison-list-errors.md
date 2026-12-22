---
issue: 663
summary: "Standalone comparison list read failures return input status 2"
---

## CamCraftLabs#663 - Report comparison list read failures

**Decided.** The standalone comparator returns status 2 with a path-specific
diagnostic when its program list cannot be read or decoded as UTF-8. It stops
before evidence reads, summaries or output writes. Selection syntax is unchanged.

**Why.** These input failures previously escaped as Python tracebacks with status
1, unlike the documented input-error contract. Six subprocess cases reproduce
missing paths, directory paths and invalid UTF-8, with absent and existing reports.

**Dropped.** Replacing malformed bytes could select a different filename. Treating
an unreadable list as empty would hide the cause. Neither is appropriate.

**Cost to change.** Update the CLI contract and regression expectations together.
No report schema, dependency or control rule changes.

**Fold-in.** Target CamCraft test tooling beside its external rs274 comparison
harness; standard library only. Draft CamCraft issue: "Report unreadable
postcheck comparison lists with status 2, preserving prior comparison evidence".
The maintainer decides fold-in; broader CamCraftLabs#663 coverage remains open.
