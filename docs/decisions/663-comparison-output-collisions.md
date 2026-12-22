---
issue: 663
summary: "refuse comparison summaries that alias selected input evidence"
---

## CamCraftLabs#663 - Preserve inputs when publishing a comparison

**Decided.** Before comparing or printing, refuse a summary destination that
aliases the list or any selected source, interpreter output or checker report.
Use resolved paths and existing file identity; return status 2 with recovery
instructions and preserve existing files. Our synthetic `compare` program
reproduces the checker report being overwritten by the summary.

**Why.** The summary and checker report otherwise share `postcheck/compare.json`.
Publishing a comparison must not destroy the evidence that produced it. This is
an evidence publication decision, not a change to control facts or findings.

**Dropped.** Moving the summary would break existing consumers. Checking only
the literal name `compare` would miss normalized paths, symlinks and hard links.

**Cost to change.** Renaming the summary needs coordinated reader changes. This
preflight does not serialize concurrent filesystem changes or guard earlier
`run.sh` writes. Fold into CamCraft test tooling with the comparator and tests;
no new dependency. Draft CamCraft issue: preserve saved post-checker evidence
when the comparison output aliases an input. The broader CamCraftLabs#663
rollout remains.
