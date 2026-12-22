---
issue: 768
summary: "Refuse existing non-directory memory paths instead of reporting empty memory"
---

## CamCraftLabs#768 - Existing translation-memory paths must be directories

**Decided.** Loading memory refuses an existing non-directory root or selected
language path, including dangling symbolic links. Missing and empty directories
remain valid for a first run; links to existing directories remain supported.
The CLI reports status 2 with the invalid path and the expected folder layout.
No record schema or dependency changes.

**Why.** Treating these paths as absent could replace translated pages with
English fallback and report all segments pending, hiding a malformed input
selection. Our subprocess regression exercises five commands with both invalid
path levels and verifies preservation of previous pages, reports and memory.

**Dropped.** Requiring every memory directory to exist would prevent first runs.
Rejecting every symbolic link would disrupt valid directory aliases. Validating
every language before any command runs would require a broader transactional
change; earlier languages may still complete before a later error.

**Cost to change.** Removing this check restores silent fallback for invalid
paths. Detecting nonexistent typos would require an explicit first-run policy.

**Fold-in.** Target CamCraft's documentation translation tooling if adopted,
with no new dependency. Draft CamCraft issue: preserve translated output when a
selected memory path exists but is not a directory; carry the CLI regressions
and recovery guide. CamCraft's maintainer decides adoption.
