---
issue: 1557
summary: "the release notes say the SolidCraft 0.76.0 sentence once: the four 1552 fragments go and the 1338 fragment names both issues, the 1552 decision file no longer says the new app ID is referenced nowhere, and the SELENE-functional note names the 0.76.0 run"
---

## CamCraftLabs#1557 - The same sentence once in the release notes, and the two notes of 0.76.0

**Decided.**

- The four `1552-newest-solidcraft.md` fragments go. Each plugin's pending
  `1338-newest-solidcraft.md` fragment keeps its sentence and now cites both issues,
  `CamCraftLabs#1338` and `CamCraftLabs#1552`, so the release notes carry the sentence once until
  the plugins' next release.
- The sentence in `docs/decisions/1552-solidcraft-076.md` that the new app ID
  (`io.tangencylabs.solidcraft`) is "referenced nowhere in this repository" is replaced: the ID is
  referenced where it is already right, the Flatpak log path in
  `release/solidcraft-machinability/repo/README.md` and the getting-started guides in `pilot/scbook`.
  The gone `solvecraft-cli` and `SOLVECRAFT_*` names stay "referenced nowhere", which `git grep`
  confirms.
- The SELENE-functional note in `crates/make-parametric-plugin/ci/corpus.json` names 0.74.0, 0.75.0
  and 0.76.0: the CI run of 0.76.0 stopped that design with the same `exit -9`.

**Why.** The reviews of CamCraftLabs#1556 (PR #1556) found the same sentence twice in one release's
notes and the two wrong notes above; CamCraftLabs#1557 gathered them. A fragment that waits for a
release states the minimum once (CamCraftLabs#1552, "Dropped"), and a decision file that names where
a fact lives must name it right.

**Dropped.** Letting a test hold the fragments to the pin, the other way out the review offered: it
would add a test where the text now needs none, and the 1338 fragment is already rewritten at each
pin move. A per-release fragment without the 1338 citation: the sentence would lose its issue.

**Cost to change.** Text only. Reinstating a per-release fragment means a new file in each plugin's
`changelog.d/`; correcting the app ID sentence again means editing this file's own decision.
