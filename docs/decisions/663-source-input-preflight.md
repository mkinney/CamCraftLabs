---
issue: 663
summary: "Check harness source readability and UTF-8 before reserving output"
---

## CamCraftLabs#663 - Source input preflight

**Decided.** Read every selected source as UTF-8 before reserving harness output
or starting tools. Read in bounded chunks; preserve list whitespace and LF-only
boundaries. Name the failed source and return status 2. The checker retains its
own read and validation after preflight.

**Why.** A bad later source otherwise starts the build and earlier checks and
leaves a reserved run, even though no comparison can complete. Early refusal
lets a user repair the input and reuse the same output path.

**Dropped.** Trusting existence alone misses directories, access failures and
invalid encoding. Caching source contents would change the harness evidence
workflow and require a separate snapshot contract.

**Cost to change.** Valid sources are read twice. Concurrent edits still require
a fresh run after a later failure. This adds no machining acceptance rule,
dependency or comparison schema.

**Fold-in.** Carry the shell preflight, subprocess regression and recovery guide
into CamCraft's test tooling. Draft CamCraft issue: check source readability
before starting the external rs274 comparison harness. No new dependency.
