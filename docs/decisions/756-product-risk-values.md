---
issue: 756
summary: "Refuse unknown risk values before exporting product terminology worksheets"
---

## CamCraftLabs#756 - Product worksheet risk values

**Decided.** The product worksheet exporter accepts only `high`, `medium` and
`low` English risk values. It validates every source row before filtering or
creating output, reporting the source, term and invalid value. No normalization
or automatic risk assignment occurs. The worksheet columns remain unchanged.

**Why.** A misspelling of `high` previously removed a confusing term silently
from a `--high-risk` worksheet. Domain filtering could hide the same defect.

**Dropped.** Treating unknown values as non-high silently loses review coverage.
Automatically choosing high or trimming values conceals a source-data error.

**Cost to change.** Additional risk levels require an explicit selection policy,
updated tests and documentation. Existing custom tables with unknown values
must correct them before export. No dependency added. At CamCraft fold-in,
carry the exporter, tests and guide together under a linked CamCraft issue.
