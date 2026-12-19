---
issue: 116
summary: "schema-fingerprint: a read-only manifest and static shape hashes over CamCraft's saved project types; compare two commits and replay the last 20 saved-type merges; missing version bumps and migration fixtures become shared findings, never CamCraft posts"
---

## CamCraftLabs#116 - schema-fingerprint

**Decided.** A new crate `schema-fingerprint` reads a CamCraft clone read-only and hashes the normalised shape of every top-level `struct` or `enum` under `crates/app/src/project` that derives `Serialize` or `Deserialize`. The contract is data in `lane/schema-fingerprint.toml`: source roots, the version file, the fixture roots, fixture markers and the replay path. `compare` fingerprints two commits; `replay` walks the last 20 first-parent merge commits that touch saved-type sources and compares each merge base with the merged head. A changed shape with no changed `*PROJECT_VERSION` constant is `SCHEMA-FP-SHAPE-NO-VERSION`; a changed shape with no changed fixture under the configured fixture roots is `SCHEMA-FP-NO-MIGRATION-FIXTURE`. Both are findings in the shared CamCraftLabs#34 form. Nothing is posted on CamCraft. The extractor reads only top-level, column-0 items of non-test source files (`*_tests.rs`, `tests.rs` and `tests/` are excluded), and a serde derive it cannot read — no item header, or a body with no close — is reported in the comparison's `skipped` list, so nothing fails silently. The cache-key and generator-setting types the issue names are outside the project root and are not covered yet; the doc's Limits say where they are and that a manifest root covers them.

**Why.** The issue asks for a shift-left check of saved structs, cache keys and generator settings before an old file loads wrong. Static source extraction works on a read-only clone, needs no CamCraft build and keeps the clean-room boundary: only hashes, type names, versions and fixture paths leave the clone. The manifest keeps the contract reviewable and lets another persistence root be added without a code change. The two findings match the two failure modes the issue names: no version bump and no migration fixture. The shared form makes each finding actionable without reading the code.

**Names.** The tool is `schema-fingerprint`. Control facts keep the name `ncfacts` from CamCraftLabs#32; this PR does not introduce or restore the old `kg` name.

**Dropped.**
- *Compiling CamCraft or using Rust reflection.* It would need a build of a foreign workspace and could expose private state; the issue only needs the declared shape.
- *A full Rust parser crate.* The project module uses one top-level item style; a small extractor plus seeded tests covers it with fewer dependencies. A grammar failure is a manifest or extractor change, not a silent guess.
- *Hashing whole files or git blob ids.* Comments, formatting and unrelated code would change the hash and bury the saved-shape signal.
- *Treating every project-file change as a saved-type change.* Replay first keeps merges that touch saved-type source files; rows with no detected shape change are still shown, so a miss is visible.
- *Filing or commenting on CamCraft.* The issue says nothing is posted there. Findings stay in Labs for the owner to judge.
- *A new name for control facts.* `ncfacts` stays the name; this tool does not read or write them.

**Dependencies.** `sha2` gives a stable SHA-256 shape hash; `toml` reads the lane manifest in the same format as the other lane data; `serde` and `serde_json` decode the manifest and write the report; `findings` is the existing shared-form path crate. All are already used in this workspace, except the direct `sha2` edge, which was already in the lock file.

**Cost to change.** Small. The manifest can add roots or fixture markers. The extractor is one module; a new persistence style is a new extractor function or manifest version. The rule ids and JSON report are stable, so a later compatibility check can consume them without a rename.
