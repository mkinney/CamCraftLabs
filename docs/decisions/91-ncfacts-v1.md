---
issue: 91
summary: "ncfacts v1: citation fields (url, printed_page, source_sha256), trust-level enum replaces verified, nc-lint citation form, CI source denylist, contributing guide"
---

## CamCraftLabs#91 - ncfacts v1: citation fields, trust levels, intake denylist, contributing guide

The work the 2026-12-07 audit left of CamCraftLabs#2 (tracked in #91): the owner's citation fields, the trust levels of the issue scope, the nc-lint citation form, the CI intake check and the contribution guide. The v0 decisions are in [2-ncfacts-schema.md](2-ncfacts-schema.md).

### v1 citation fields: optional `url`, `printed_page`, `source_sha256`

**Decided.** A fact may carry `url` (a link to the document, only when the publisher offers it freely; the loader requires `https://`), `printed_page` (the number printed on the page, when it differs from `pdf_page`) and `source_sha256` (SHA-256 of the source document, 64 lower-case hex characters). All three are optional; a v0 line without them loads unchanged. `edition` already existed and stays. The schema is `schema/ncfacts-v1.schema.json`; the v0 schema file stays for reading old files.

**Why.** The owner asked for these on 2026-12-06: a person with a paper manual looks for the printed page; facts can change between revisions, so a link and a hash let two people confirm they cite the same edition. `kb_sha` never reached the schema, so the rename becomes "add `source_sha256`".

**Dropped.** Making the fields required: the 109727 committed facts (96 files) have no URLs or hashes yet, and a required field would rewrite every line for no gain. Storing the document itself or its page text: the manuals are not committed and some are not free. Validating that a `url` resolves: the intake check would need the network and would break on dead links; the loader only checks the shape.

**Cost to change.** Low: all three are optional and additive; a later pass can fill them per control. Dropping one later means a schema change and a data rewrite, as for any field.

### The trust-level enum replaces `verified`; every level counts as verified

**Decided.** The `verified` field is replaced by `trust` with the three levels of the issue scope: `page-checked`, `independent-extraction-agrees`, `machine-confirmed`. A v0 line (`"verified":"yes"`) still reads and means `page-checked`; the writer always emits `trust`. The committed data migrates line for line (no claim dropped; the count per control stays pinned). `Trust::is_verified()` is true at every level, and the rule generator and its drift check accept any level: each level names a check the claim passed. The loader reads `yes` only under the v0 `verified` key and the three levels only under `trust`, so the loader is as strict as the v1 schema (pinned by `each_trust_value_is_read_only_under_its_own_key` in the loader tests of both crates).

**Why.** The scope asks for the three levels; `verified: yes` mapped to `page-checked` alone. A fact raised to `machine-confirmed` — exactly what the contribution guide asks a machine owner to do — must not break `nc-lint gen` or the drift test, so "verified" becomes "checked at some level" rather than "equal to page-checked".

**Dropped.** Keeping `verified` as a boolean beside `trust`: two fields that can disagree. Trust as part of the fact key: a fact would multiply when its level rises, and the merge would treat the same claim as new. Ordering the levels in the type (an `Ord`): nothing uses an order today; each level is a check, not a score.

**Cost to change.** Medium: the migration touched every data file (one field per line, same order). A new level must be named in `trust_of`, the schema and `is_verified`; old readers reject it, so a level is added with a loader that knows it.

### nc-lint findings print `<document> <edition> p.<printed_page or page>`

**Decided.** A rule's `source` table may name `edition` and `printed_page`; a finding prints `<document> <edition> p.<printed_page or page>`, leaving the edition out when the rule names none and falling back to the PDF page when no printed page is known. The `doc` and `page` fields of a finding stay as they were, so the fold-in parity test is unaffected. `camcraft-nclint` mirrors the change.

**Why.** The owner's scope of 2026-12-06 fixes this citation form; it is the same form `Fact::citation()` builds for the data side.

**Dropped.** Changing the `doc`/`page` fields to the printed page: they are the PDF-page citation the rules and the drift check use, and the parity test compares them. Printing the edition in brackets or quotes: the owner's form is bare.

**Cost to change.** Low: the form lives in two `citation()` functions (the Labs crate and the fold-in crate) and one test file. No rule file carries an edition yet; adding one is a one-line change per rule.

### CI source denylist

**Decided.** `crates/ncfacts/tests/denylist.rs` fails when any committed fact's `source` contains a denied substring (case-insensitive): `autodesk`, `fusion 360`, `hsmworks`, `renishaw`, `wips`, `.cps`, `measuring cycles`, `cam driven probing`, `probing macro`. The list encodes AGENTS.md (no Autodesk posts or output, no probing macro code) and the pilot audit's drops (the Siemens Measuring Cycles manual, Tormach's CAM Driven Probing page; no exported fact names Autodesk, Fusion, HSMWorks, Renishaw or WIPS). The test runs in CI with the rest of `cargo test --all`.

**Why.** Scope 4 asks for a clean-room source filter in CI. The source string is the only derivation signal the committed data carries, so the check is on it; the copied-text check needs the private page text and stays a manual audit.

**Dropped.** Denying `fusion` alone: it would hit Mazak's MAZATROL FUSION manuals, a legitimate control source; `fusion 360` and `autodesk` catch the Autodesk product. Denying `post` or `macro`: Tormach's *PathPilot Post Processor Guidelines* and the macro-programming manuals are kept on purpose (docs/ncfacts-audit.md). Checking `note` and `object` too: the audit dropped probing subjects by subject (`held_out_sources_are_absent` in `data.rs`); the denylist stays on the source, where derivation is named.

**Cost to change.** Low: the list is one const in one test file. A new denied source means one line; a false positive means rewording a source or narrowing the pattern, with the audit doc as the record.

### Contributing guide with a loader-checked example

**Decided.** `docs/ncfacts-contributing.md` tells a machine owner how to add a `machine-confirmed` result: the control and version, the test program, the observed result, and the fact fields that carry them. `crates/ncfacts/tests/contributing.rs` loads the guide's example line, so the guide cannot show a fact the loader rejects.

**Why.** Scope 5 asks for the guide; the test keeps the example honest as the format evolves.

**Dropped.** Committing real test programs under `data/`: a fact line is the claim; the program belongs in the pull request that raises the trust, where a reviewer can run it. A separate `machines/` entry per confirmation: machine files are for nc-sim's machine profile, not for fact trust.

**Cost to change.** Low: the guide is prose; the test reads its first ```json block. A second example means the test reads more blocks.
