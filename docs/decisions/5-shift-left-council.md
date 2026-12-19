---
issue: 5
summary: "Shift-left council 2026-12-06 published: answers as received apart from sanitization, operator's section 6 kept apart, raw data and scripts not published"
---

## CamCraftLabs#5 - Shift-left council 2026-12-06 published

**Decided.** The eleven answers, the brief, the synthesis report and three data files are published under `docs/council/2026-12-06/`. The answers are published as received, except for the sanitization below. The report has a section 6, "Added by the operator, not from the council". It is kept apart from the council's text, and its licences are the operator's reading and must be confirmed before use. The raw data and the scripts behind the data files are not published. There is no decision file per answer; this one file covers the PR.

**Why.** The ideas should be open for the maintainer and for later work. Changing the answers would hide what each model said, so only private details were taken out. Naming the operator's additions in their own section lets a reader see which ideas came from the council and which did not. The data files describe their method, and the raw data and scripts contain private details, so the files say that they are not published. A decision file for each answer would record no decision: the answers are input, and the ideas become decisions only when an issue or a PR takes them up.

**Dropped.** Sanitizing by rewriting answers in our own words (it would no longer be what the models said). Mixing the operator's tools into the council's ideas (it would give them a vote they did not get). Publishing the raw data and scripts (they hold private names and paths). One decision file per answer. Merging the tracking issue with this PR: the issue stays open for the ideas.

**Sanitized.** By category: host and box names, local paths, private test files, personal and account names (the owner is now "the maintainer"), agent ids, emails, IPs and handles, keys, costs and limits, and links to GitHub repositories other than NeoTech/Camcraft. The private manual library had a short name in the answers; it is now written out. A case-insensitive search for each category finds 0 hits. This was done so that no private data goes into a public repository, as AGENTS.md requires.

**Cost to change.** Low. The PR is Markdown only and changes no code or process. If a later fix needs another sanitization, it is a text edit, but an earlier revision stays in the git history.
