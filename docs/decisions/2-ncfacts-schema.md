---
issue: 2
summary: "ncfacts v0: JSONL claims keyed by control/subject/qualifier/predicate, audited pilot export, serde loader"
---

## CamCraftLabs#2 - ncfacts v0: schema, pilot export, loader

Pilot of the open fact format. Schema: [`docs/ncfacts.md`](../ncfacts.md). Audit of the export: [`docs/ncfacts-audit.md`](../ncfacts-audit.md).

### One JSON line per claim, keyed by control, subject, qualifier, predicate

**Decided.** Facts live in `data/ncfacts/<control>.jsonl`, one claim per line, sorted by key then object, source and page. The key is `(control, subject, qualifier, predicate)`; several claims may share a key. Claim fields: `object`, optional `note`, `source` (public title and part number), optional `edition`, `pdf_page`, `extractor`, `verified`, `extracted_at`. A JSON Schema (`schema/ncfacts-v0.schema.json`) and the Rust loader enforce the same rules; unknown fields are errors.

**Why.** A line-per-claim file makes a merge a union of lines and a review a line diff, and keeps every claim with its own source, so a merge never overwrites. The key is the one the extraction already used, so the export needed no remodelling (14655 facts, 0 key collisions after mapping sources).

**Dropped.** TOML (as for nc-lint rules): fine for 20 hand-written rules, poor for 10,000 generated lines. One JSON document per control: every change rewrites a large array, and diffs are noisy. Model, firmware and trust levels as key fields now: the pilot data has no firmware dimension yet, so they would be empty. They are v1 work (see `docs/ncfacts.md`).

**Cost to change.** Low while only the pilot reads the data. Adding a field is additive. Changing the key means re-sorting the files and a loader change in one module (`fact.rs`).

### Audit rules for an export

**Decided.** An export keeps only `verified = yes` facts. It drops facts from probing-macro and other-vendor post sources (here, the whole Siemens Measuring Cycles manual and Tormach's CAM Driven Probing page). A probing or measuring cycle in another source is dropped by subject, with all its predicates (here six ShopMill/ShopTurn measuring-cycle subjects, 24 facts), not one key at a time. It rewrites any `note` or `object` that shares a run of 8 or more words with the cited page, and re-checks the whole export afterwards. It replaces internal document ids with public titles. A source with no public title or part number is held out, listed in the audit by key and page only (here `DMG-Trainings-Akademie-840D-Tabellen-NHX5000`, 462 sinumerik-840d facts). Bulk alarm/message lists go into `data/` only for open docs (LinuxCNC, Grbl, PathPilot); for FANUC, Haas and Sinumerik they are held out and listed in the audit for the owner to decide.

**Why.** These are the clean-room and private-data rules of AGENTS.md, applied mechanically so that a reviewer can repeat them. The 8-word rule is a simple, strict test of copying. A complete alarm list from a proprietary manual may carry database-right risk even when each entry is in our own words.

The measuring-cycle drop and the DMG hold-out came from the review of PR #12: the first export dropped only the `is_a` keys of the measuring subjects and kept the DMG extraction id as `source`.

**Dropped.** Keeping the ShopMill/ShopTurn measuring dialogs as operator-cycle behaviour: the same reasoning as the whole Measuring Cycles manual applies, and a split by predicate is hard to review. Keeping the DMG facts under the extraction id: the format requires a public title, and it is not clear that the tables were published. Per-fact human review of all 14655 facts (too slow for a pilot; the mechanical rules plus a re-check gave 0 remaining hits). Keeping the measuring-cycle manual's non-probing facts: that source is a probing-cycle manual as a whole.

**Cost to change.** The scripts that run the audit read the private extraction and the user's own document library (kb) and stay outside the repo. A different threshold or rule means a re-export of the data files. The copied-text check (intake check 4 of CamCraftLabs#2) is therefore not in CI: it compares each field with the text of the cited page, and those pages are private and may not be committed. CI checks what needs no private data: the schema and key rules, sort order, duplicates, line ends, calendar dates and the pinned per-control counts. An in-repo n-gram checker that runs against a page corpus the contributor supplies locally is follow-up work. If the DMG tables turn out to be a published document, naming it (title and edition) brings the 462 facts back with a re-export.

### Loader: serde + serde_json, no other dependency

**Decided.** `crates/ncfacts` reads the JSONL with `serde` (derive, `deny_unknown_fields`) and `serde_json`. It checks the key and field rules, the sort order and duplicates, and queries by control, subject or key. It is at least as strict as the schema: required fields have no serde default (a line without `qualifier` fails), lines must end in `\n` with no `\r` and a final newline, and `extracted_at` must be a real calendar date. The data test pins the fact count of each control from the audit. A test loads every committed data file; another checks that a cited nc-lint rule fact (`HAAS-NGC-MILL-02`) is present.

**Why.** `serde` is already used by nc-lint. `serde_json` is the usual reader for JSON. The data test turns the intake checks of CamCraftLabs#2 into a normal `cargo test` in CI.

**Dropped.** A hand-written JSON parser (more code, more bugs). A JSON Schema validator crate (a large dependency; the loader checks the same rules in about 130 lines).

**Cost to change.** Low: the loader is about 350 lines in three modules. CamCraft's maintainer decides on `serde_json` at fold-in.
