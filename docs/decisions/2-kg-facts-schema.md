## CamCraftLabs#2 - kg-facts v0: schema, pilot export, loader

Pilot of the open fact format. Schema: [`docs/kg-facts.md`](../kg-facts.md). Audit of the export: [`docs/kg-facts-audit.md`](../kg-facts-audit.md).

### One JSON line per claim, keyed by control, subject, qualifier, predicate

**Decided.** Facts live in `data/kg-facts/<control>.jsonl`, one claim per line, sorted by key then object, source and page. The key is `(control, subject, qualifier, predicate)`; several claims may share a key. Claim fields: `object`, optional `note`, `source` (public title and part number), optional `edition`, `pdf_page`, `extractor`, `verified`, `extracted_at`. A JSON Schema (`schema/kg-facts-v0.schema.json`) and the Rust loader enforce the same rules; unknown fields are errors.

**Why.** A line-per-claim file makes a merge a union of lines and a review a line diff, and keeps every claim with its own source, so a merge never overwrites. The key is the one the knowledge graph already uses, so the export needed no remodelling (15141 facts, 0 key collisions after mapping sources).

**Dropped.** TOML (as for nc-lint rules): fine for 20 hand-written rules, poor for 10,000 generated lines. One JSON document per control: every change rewrites a large array, and diffs are noisy. Model, firmware and trust levels as key fields now: the pilot data has no firmware dimension yet, so they would be empty. They are v1 work (see `docs/kg-facts.md`).

**Cost to change.** Low while only the pilot reads the data. Adding a field is additive. Changing the key means re-sorting the files and a loader change in one module (`fact.rs`).

### Audit rules for an export

**Decided.** An export keeps only `verified = yes` facts. It drops facts from probing-macro and other-vendor post sources (here, the whole Siemens Measuring Cycles manual and Tormach's CAM Driven Probing page). It rewrites any `note` or `object` that shares a run of 8 or more words with the cited page, and re-checks the whole export afterwards. It replaces internal document ids with public titles. Bulk alarm/message lists go into `data/` only for open docs (LinuxCNC, Grbl, PathPilot); for FANUC, Haas and Sinumerik they are held out and listed in the audit for the owner to decide.

**Why.** These are the clean-room and private-data rules of AGENTS.md, applied mechanically so that a reviewer can repeat them. The 8-word rule is a simple, strict test of copying. A complete alarm list from a proprietary manual may carry database-right risk even when each entry is in our own words.

**Dropped.** Per-fact human review of all 15141 facts (too slow for a pilot; the mechanical rules plus a re-check gave 0 remaining hits). Keeping the measuring-cycle manual's non-probing facts: that source is a probing-cycle manual as a whole.

**Cost to change.** The scripts that run the audit read the private knowledge graph and kb and stay outside the repo. A different threshold or rule means a re-export of the data files.

### Loader: serde + serde_json, no other dependency

**Decided.** `crates/kg-facts` reads the JSONL with `serde` (derive, `deny_unknown_fields`) and `serde_json`. It checks the key and field rules, the sort order and duplicates, and queries by control, subject or key. A test loads every committed data file; another checks that a cited nc-lint rule fact (`HAAS-NGC-MILL-02`) is present.

**Why.** `serde` is already used by nc-lint. `serde_json` is the usual reader for JSON. The data test turns the intake checks of CamCraftLabs#2 into a normal `cargo test` in CI.

**Dropped.** A hand-written JSON parser (more code, more bugs). A JSON Schema validator crate (a large dependency; the loader checks the same rules in about 130 lines).

**Cost to change.** Low: the loader is about 350 lines in three modules. CamCraft's maintainer decides on `serde_json` at fold-in.
