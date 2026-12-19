---
issue: 695
summary: "one file per entry instead of shared lists: decision index lines in front matter (the index is printed, not committed), changelog fragments in `changelog.d/`, one JSON file per rule, source and open question, sketches and independent checks collected by `build.rs`; the `union` merge driver of CamCraftLabs#600 goes away; `scripts/layout/split_shared.py` moves an open branch"
---

## CamCraftLabs#695 - One file per entry, so that PRs do not conflict

**Decided.** A PR adds files of its own and no line to a shared list. [docs/layout.md](../layout.md) has the table of what goes where.

- **Decision index.** The index line is `summary` in the front matter of the decision file. `scripts/layout/decisions.py` prints the index; CI runs it with `--check`. The index is **not** committed. The issue asks for a generated index that CI checks for staleness, but a committed one is a shared file: two PRs would each add a row at the same place and conflict again.
- **Changelog.** One fragment per PR in `crates/<plugin>/changelog.d/`. `scripts/layout/changelog.py --release` writes the section and deletes the fragments.
- **Rule table (data format).** `data/<tool>/rules.json` keeps its head (note, weights, service tips). Each rule is `rules/<RULE>.json`; for the mold tool also `sources/<id>.json` and `open_questions/<ID>.json`. The content of an entry is unchanged but for three optional fields: `part_check` (was the list `hit::PART_RULES`), and `seeded_by` (was a list in a test). The process table has no list of rules any more: it is filled from the `processes` of each rule. An entry left in `rules.json` is an error, so a wrong merge cannot hide one.
- **Code.** `build.rs` (standard library only, no new dependency) collects the rule files, the sketches and the files of `src/checks/`.
- **Merge driver.** `.gitattributes` with `merge=union` is removed. It hid conflicts that GitHub then reported, and it could put an entry under a released version (the known risk of CamCraftLabs#600). The merge trains themselves stay as CamCraftLabs#600 decided.

**Why.** On 2026-12-18, 11 reviewed and green PRs were left out of train #694 because of conflicts in these files. 30 of 37 open PRs changed the decision index.

**What changes for users.** The "what was checked" list of the moldability page is in the order of the rule ids, not in an order by hand. No finding, text or limit of a rule changes.

**Dropped.** A committed index made by a bot on `main`: a bot with write access for a table that one command prints. Keeping the `union` driver: GitHub's merge ignores it. One crate per rule: much more than the problem needs. Moving every check to `src/checks/`: many share intermediate results, and the open PRs change that code now.

**Cost to change.** The files can be joined to one table again by a script; the loaders have one function (`fill`) that reads the entries.
