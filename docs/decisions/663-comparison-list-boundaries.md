---
issue: 663
summary: "Comparison lists use LF boundaries, matching the shell runner"
---

## CamCraftLabs#663 - Preserve list entry boundaries

**Decided.** Read comparison and lane archive selections as UTF-8 with newline
translation disabled, and split only at LF, as the runner's `IFS= read -r` does. Carriage returns,
form feeds and Unicode line separators remain part of a filename. CRLF lists
therefore include a carriage return in each selected name, matching the runner.

**Why.** Python universal newline translation and `splitlines()` selected different
paths from the shell. Synthetic subprocess regressions reproduce the disagreement
for six non-LF separators, with and without a final LF. The archive extractor
uses the same boundaries for both rs274 and GRBL, retaining its path allowlist
and refusing interior empty selections. CLI archive regressions cover literal
CRLF entries as filenames ending in CR, and preserve list bytes.

**Dropped.** Normalizing CRLF or Unicode separators would change the selected
program identity and could compare evidence for another program.

**Cost to change.** Any new list format must change all consumers together and
retain explicit filename identity tests. The comparison output schema is unchanged.

**Fold-in.** This standard-library-only harness belongs in CamCraft test tooling.
Draft CamCraft issue: preserve LF-only program selections in the external rs274
comparison harness (refs CamCraftLabs#663). No dependency or GPL boundary changes.
