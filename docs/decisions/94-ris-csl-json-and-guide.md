## CamCraftLabs#94 - RIS, CSL-JSON and the bring-your-own-library guide

**Decided.**

- `refs import-ris` reads the public two-character RIS tag format with no new dependency. It supports the citation tags this record needs (`TY`, `AU`, `T1`/`TI`, `PY`/`Y1`, `DO`, `SN`, `PB`, `JO`, `T2`, `ET`, `KW`, `UR`), maps the common RIS types to the record types, validates an `SN` with the existing ISBN check-digit rules, and leaves a record out with its record number and reason when type, title, year, publisher or public citation is missing.
- `refs import-csl` reads a CSL-JSON array or one item, and `refs export-csl` writes a CSL-JSON array. CSL-JSON `archive`/`archive_location` carries an arXiv id; a preprint is exported as a `report` with `status: prepublished` and read back as a preprint; `keyword` carries topics. A CSL item `id` is kept only when it is already a lower-case letters-and-digits cite key; otherwise the record id rule derives one. The Labs-internal `used_by` field has no CSL-JSON meaning and is not exported.
- Both readers return the existing `Imported` result, so the command line keeps the same JSONL output, skipped-record messages and exit code as BibTeX and PDF import. Round-trip tests cover RIS through CSL-JSON and export, and all 106 published records through CSL-JSON export and import.
- `docs/bring-your-own-library.md` is the guide: documents stay in a local folder, the tools write only to stdout, the audit runs before a contribution, and the pull request carries data rather than documents. It uses the current `ncfacts` and `ncfacts-extract` names.
- The two remaining items land in one PR because they share the `refs` crate, record type and command surface, and together stay small. The guide documents the same commands and audit already required by the issue.

**Why.** The audit of CamCraftLabs#20 left these items in CamCraftLabs#94. The formats are public and the subset a citation needs is small, so a dependency-free reader keeps the crate's fold-in surface unchanged. Reusing `Imported`, the id rule and the citation rule keeps one behaviour for every input format. The guide is the issue's "bring your own library" deliverable and makes the local-input, public-data boundary explicit.

**Dropped.** A RIS or CSL-JSON crate: the citation subset is smaller than the dependency and its fold-in decision. RIS export: the issue asks for RIS import only, and CSL-JSON plus BibTeX already cover the shared export path. Arbitrary CSL-JSON fields, dates beyond a year, editors, volumes and pages: the `Ref` record does not carry them, so writing them would invent data. Mapping every CSL-JSON type one-to-one: unknown types become `misc`, and a preprint is a `report` with the public `status` field so the existing record type survives. Committing real RIS or CSL-JSON fixtures: the tests use small invented records, as the PDF tests do. A separate guide PR: it would restate the same commands without adding a boundary.

**Cost to change.** Low for the guide. Medium for a format: a new tag or CSL field needs a mapping decision, a test and a line here. `Ref` would need new fields before volume, issue, page or editor data could be kept; the current merge and audit would then need to know whether those fields are claims or local metadata.

**Dependencies.** None new. The crate keeps `serde` and `serde_json`, which the workspace already uses.
