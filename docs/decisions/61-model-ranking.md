---
issue: 61
summary: "Model ranking by swarm role published: matrix, CSV, method with a rerun path, review key and cleaned scripts; role case files and raw answers not published; information, not a trust rule"
---

## CamCraftLabs#61 - Model ranking by swarm role (2026-12) published

**Decided.** The model-by-role bench of 2026-12-06 is published under `docs/models/2026-12-06/`: `README.md` (the
matrix of 16 models by 9 roles with scores 0-100, cost and time per task; a recommended model and a cheap alternative
per role; local models; caveats), `results.csv` (the matrix in long form, one row per model and role, with the cost
basis of each cell), `method.md` (what each test asks, the task sets, the answer keys and when they were written, the
scoring formulas and weights, the model settings, how cost and time were measured, what was not tested, and how to
rerun), `review-key.md` (the 32 scored findings of the review test) and `scripts/` (cleaned copies of the runners and
scorers, the worker tasks, the scout questions and keys, and the review rules extracts). The README and the method
both say that the ranking is information for choosing models and that, under CamCraft's AGENTS.md, no agent is
trusted or refused because of its model.

**Why.** The owner asked for the ranking with a method complete enough that another person can rerun it and get
comparable numbers. The review key and the scripts are what a rerun cannot rebuild from the description alone, so
they are published. The published scorers were checked against the bench's own data before publishing: the review
scorer gives the same numbers for all 15 judged models, the scout scorer the same 10 of 10, and the role scorer the
same scores for the five models checked.

**Dropped.** Publishing the raw model answers (they quote private case files and some private run records). Publishing
the case files of the coordinator, merger, gate, second-session and relay tests and the review session log (they hold
account names, session ids, host names and private run records); they are described in words in `method.md` instead,
so a rerun builds its own cases and gets comparable, not identical, numbers. Publishing the kg manual pages and key
facts (manual text). One combined score per model (the rule roles are at the ceiling; a mean would hide that review is
the only role that ranks). Publishing the account's API budget and credit figures.

**Sanitized.** By category: host and box names (now "a local GB10 box" and "a separate Linux machine"), IP addresses
and ports, account, subscription and login names, session and agent ids, keys and key files, local paths, private
library names and contents, and private run-record names. The scripts read keys and endpoints from the environment;
the two remote CLIs became a generic `cmd` backend, and case-specific values moved from the scorers into `key.json`.
Two example names in one issue text were replaced with neutral ones. A case-insensitive search for each category
finds only false positives in the PR (Python `len(`, the merger case id `M1`, a dummy commit identity in the snapshot script). Model ids and public PR and issue numbers of NeoTech/Camcraft and NeoTech/agent-swarm are kept.

**Cost to change.** Low. The PR adds documents and scripts that nothing else runs; CI does not run them. A later
bench goes in its own dated folder. A later sanitization is a text edit, but an earlier revision stays in the git
history.

**Empty answers (review round).** An empty answer counts 0 only when the call ended without an error; a call that raised (HTTP, timeout) or a failed kg judge is `n/t`. All empty cells of this run were checked: none had an error (method.md section 6).
