---
issue: 10
summary: "Fold-in crates `camcraft-nclint` and `camcraft-ncfacts`: JSON rules generated from TOML with a parity test, only CamCraft's workspace dependencies, a CI job that copies the crates into a CamCraft clone"
---

## CamCraftLabs#10 - Fold-in-ready crates camcraft-nclint and camcraft-ncfacts, checked inside a CamCraft workspace

**Decided.** Two new crates sit next to the Labs crates: `crates/camcraft-nclint` and `crates/camcraft-ncfacts`. They are the fold-in form: the same engines, with CamCraft's conventions. Edition 2024 and MSRV 1.95 come from the workspace. The only dependencies are `serde`, `serde_json` and `thiserror`, written as `{ workspace = true }`; the Labs root manifest now has a `[workspace.dependencies]` table with the same three entries as CamCraft's, so one manifest is valid in both workspaces. Errors are `thiserror` enums (`camcraft_nclint::Error`, `camcraft_ncfacts::Error`). The API is `camcraft_ncfacts::FactSet::{load, query}` (with a `Query` builder) and `camcraft_nclint::{RuleSet::load, RuleSet::builtin, lint}`; a `Finding` has the line, the rule id, and the cited fact (`doc`, `page`, `fact`).

Rules are JSON. The six rule files ship inside the crate (`crates/camcraft-nclint/rules/*.json`) and `RuleSet::builtin(control)` reads them. The TOML files in `rules/` stay the source that people edit; the JSON files are generated from them, and the Labs test `crates/nc-lint/tests/foldin_parity.rs` fails when a JSON file is out of date (`UPDATE_FOLDIN_RULES=1` rewrites them). The same test lints four programs with both engines for all six rule sets and compares every finding.

The fold-in check is `scripts/foldin-check.sh`, run by `.github/workflows/foldin.yml`: it clones NeoTech/Camcraft `main` (shallow, read-only), copies the crates from git into its `crates/`, adds them to `members`, then runs `cargo check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` for the two crates, and fails when CamCraft's `Cargo.lock` gains any package other than the two crates. It runs on PRs that touch the crates, on pushes to `main`, nightly (CamCraft `main` moves), and on demand with a ref. The example consumer (`crates/camcraft-nclint/tests/goldens.rs`) lints CamCraft's top-level Fanuc goldens through the public API and seeds one fault into a copy; the job sets `CAMCRAFT_REQUIRE_GOLDENS=1`, so a missing golden directory fails there, while in the Labs workspace the test skips.

**Why.** The goal of this repository is code that moves into CamCraft without a rewrite. A job that does the move on every change, against the real workspace and its lint settings, finds a break when it is cheap to fix. JSON for the rules follows the issue: CamCraft has `serde_json` and no direct `toml`, and a new direct dependency is the maintainer's decision, not ours. The crate keeps its own copies of the engine modules (tokenizer, modal state, checks) because the Labs `nc-lint` crate depends on `toml` and on the Labs `findings` crate, and also holds the lane, read-back and CLI code that CamCraft does not need now; the parity test is what keeps the two from drifting.

**Dropped.**
- Making `nc-lint` depend on `camcraft-nclint` and delete its own engine copy. It would remove the duplicate, but it rewrites most of `nc-lint` (rules loading, `Finding`, advice) while CamCraftLabs#34 changes the same files. It can be done after the fold-in; the parity test makes that safe.
- Keeping TOML in the fold-in crate behind a feature. That is still a `toml` dependency for the maintainer to decide on, and a second loader to keep right.
- Including `findings` (CamCraftLabs#34) in the fold-in crate. It is a Labs crate that CamCraft does not have; `Impact` in `camcraft-nclint` is the same four-step scale as a plain enum, and `Finding::to_shared` stays in Labs `nc-lint`. Folding `findings` in is a later, separate question (listed in `docs/fold-in.md`).
- A crate named `camcraft-kgfacts`. The issue used the old name; the project's name is `ncfacts` (CamCraftLabs#32), so the crate is `camcraft-ncfacts`.
- Moving the ncfacts data (`data/ncfacts`) into the crate. It is large and has its own review path; the loader takes a directory. Where it lives in CamCraft is a question for the maintainer (`docs/fold-in.md`).
- The read-back, lane and CLI parts of `nc-lint` in the first fold-in. They use `rs274` (a separate program) and a CamCraft checkout walk; they are a CI harness, not library API.

**Cost to change.** Renaming a crate or an API item before fold-in is a search and replace in two crates and the script. Adding a rule file means a TOML file plus one `UPDATE_FOLDIN_RULES=1` run and one line in `BUILTIN` in `builtin.rs`. Merging the two engine copies later is one PR in `nc-lint` that the parity test already covers.
