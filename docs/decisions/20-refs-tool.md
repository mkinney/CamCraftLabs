---
issue: 20
summary: "refs tool part 2: BibTeX import (public identifier required), BibTeX export (roundtrip over all published refs), merge by DOI/arXiv/ISBN that keeps every claim and flags disagreements"
---

## CamCraftLabs#20 - `refs` tool, part 2: BibTeX import, BibTeX export, merge

**Decided.** A new crate `crates/refs` with a `refs` command and a library:

- `refs import-bib <file.bib>` writes `refs` JSONL on stdout. It reads `@string` macros, braced and quoted values, `#` joins, and DOI, `eprint` + `archiveprefix`, ISBN, edition. The record's `url` is only the DOI or arXiv landing page, as in [docs/refs.md](../refs.md). An entry with no DOI, arXiv id or ISBN, or with no title, year or publisher, is left out and named on stderr, and the exit code is 1 (the records that are valid are still written). This is the "a public citation for each record" rule of the issue.
- `refs export-bib <refs.jsonl>` writes BibTeX: the `id` is the cite key; a preprint is `@misc` with `eprint`, `archiveprefix` and `pubstate = {prepublished}`; a report is `@techreport`. A test exports all 106 published records, imports the result and compares them: it holds for id, authors, title, year, type, DOI, arXiv id, publisher and URL.
- `refs merge <a> <b>...` joins sets by key: DOI, else arXiv id, else ISBN (lower case). Records with one key and the same claims become one (topics and `used_by` are joined). When the title (letters and digits only, any case), the year, the family names of the authors, the type or the publisher differ, or when both records have an arXiv id, ISBN or edition and these differ, both records stay in the output and a `DISAGREE <key> <field>` line goes to stderr with exit code 1. A missing arXiv id, ISBN or edition is filled in from the later record. `url` is derived from the key and is not compared. Every compared field is either kept on both sides or flagged. Records with no key are kept and listed, never merged.
- Cite keys that are lower-case letters and digits are kept as the `id`; any other key (for example `Smith:2020`) gets the id rule of docs/refs.md.

**Why.** These are the next three "Done means" items of CamCraftLabs#20 that need no model and no PDFs, and they share one record type. Exporting the published set and reading it back is the strongest check of the BibTeX writer that is available without a second implementation. Keeping both records on a disagreement follows the issue ("keep all claims; flag disagreements") and the ncfacts rule.

**Dropped.**
- A BibTeX or biblatex crate: the subset that citations need (about 200 lines) is smaller than the dependency's surface, and CamCraft's maintainer decides each dependency at fold-in. The crate has no dependency beyond `serde` and `serde_json`, which the workspace already uses.
- LaTeX accent decoding (`{\"o}` to a letter): such names are kept as written for now, which is visible and reviewable; a later part can add it.
- RIS and CSL-JSON import, CSL-JSON export: not needed for the first slice; one format is enough to prove the record mapping.
- Merging records by title when the identifiers differ: that guesses; a human decides in the pull request. One effect: a record with a DOI and an arXiv id, and a record of the same work with only the arXiv id, get different keys (`doi:` and `arxiv:`), so they are neither merged nor flagged.
- Text outside entries: an `@` that is not followed by `{` or `(` (an e-mail address in a comment) is ignored, not an error.

**Cost to change.** The `Ref` record has two optional fields that the published file does not use yet (`isbn`, `edition`); a published record with a new field would be read without it. Adding RIS or CSL-JSON is a new module that returns `Ref`, with no change to merge or export.

**Not in this part (remain for CamCraftLabs#20).** A folder of PDFs (DOI, ISBN, title) into `refs`; a formula fact from an open-access paper as a CamCraft property test beyond the five of part 1; RIS and CSL-JSON; the `audit` command and the CI check of a contribution; formula extraction; the "bring your own library" guide.

**Dependencies.** None new: `serde` and `serde_json` are in the workspace.
