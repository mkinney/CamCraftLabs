---
issue: 32
summary: "Rename kg-facts to ncfacts and kgf to ncfacts-extract; kb only for a document library"
---

## CamCraftLabs#32 - Rename kg-facts to ncfacts; kb only for a document library

Refs CamCraftLabs#32. Applies to PR #12 (data pilot), which is the first change that carries these names.

**Decided.** The old names `kg-facts`, `kgf` and "kg" (knowledge graph) are replaced. `ncfacts` names the cited facts about NC controls: crate `ncfacts` (`crates/ncfacts`), data in `data/ncfacts/<control>.jsonl`, schema `schema/ncfacts-v0.schema.json` (new `$id`), docs `docs/ncfacts.md` and `docs/ncfacts-audit.md`, decision `2-ncfacts-schema.md`. The extraction tool `kgf` becomes `ncfacts-extract` (its rename lands in PR #11; the README row already uses the new name). `kb` now means only the general concept of a library of manuals and documents with search; a user's own kb stays on the user's computer, and this repository names no specific private library. The README glossary adds `kb` and `ncfacts` and drops `KG`. The nc-lint doc comment that said "knowledge graph" now says "ncfacts data".

**Why.** The data is a table of cited facts with few links between them, so "knowledge graph" misdescribes it. "kb" is a different thing (a document library), and the two names must not mix.

**Dropped.** Aliases or a read path for the old names: nothing was published under them, so there is nothing to keep working. A rename of the older decision text in CamCraftLabs#1, #7 and the nc-lint docs (`docs/nclint-lane.md`, `docs/pilot-report.md`) is left for the rest of issue #32, because those files are not part of this PR.

**Cost to change.** A later rename means the same moves again plus the schema `$id`. The data files hold no crate or format name, so only paths and docs change.
