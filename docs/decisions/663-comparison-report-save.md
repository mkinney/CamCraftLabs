---
issue: 663
summary: "Publish comparison reports atomically before printing summaries"
---

## CamCraftLabs#663 - Comparison report publication

**Decided.** Write the complete standalone comparison to a temporary UTF-8 file in the
output directory, close it, and replace `compare.json` before printing summaries. Save
failures return status 2 with a destination and recovery hint. Preserve the previous report
on write or replacement failure. Sources: our harness contract and Python standard-library
file-operation behavior; no interpreter code or machine evidence is used.

**Why.** Previously summaries preceded the report write, so a failed save could look like a
completed comparison and could truncate a previous report. This boundary affects evidence
consumers. The report schema and missing-evidence status remain unchanged.

**Dropped.** Direct overwrite risks partial reports. A durability guarantee using fsync and
concurrent-writer coordination is outside this local comparison tool's contract.

**Cost to change.** Callers rely on status 2 for unsuccessful publication. Replacement
creates a new file with temporary-file permissions and replaces a destination symlink
rather than writing through it. Abrupt termination may leave a temporary file.

**Fold-in.** Carry the standalone harness and regression tests into CamCraft test tooling,
without linking the GPL interpreter. No new dependency. Draft CamCraft issue: "Preserve
previous comparison evidence when report publication fails"; link back to CamCraftLabs#663.
Broader control-fact coverage, real interpreter/private-part comparisons and fold-in remain.
