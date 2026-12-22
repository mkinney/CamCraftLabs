# Fold-in guide: camcraft-nclint, camcraft-ncfacts and camcraft-clcheck

**Status, 2026-12-21:** `camcraft-nclint` has moved. CamCraft has it as `crates/nclint` (NeoTech/Camcraft#6899), with changes of its own, and the fold-in check no longer copies it. A change to the Labs crate reaches CamCraft only through a CamCraft PR. The steps below still hold for the other two crates.

For the maintainer of [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft). The work is CamCraftLabs#10 and CamCraftLabs#23/#95; the decisions are in [10-foldin-crates.md](decisions/10-foldin-crates.md) and [23-multiaxis-catalog-foldin.md](decisions/23-multiaxis-catalog-foldin.md). Three crates are ready to copy into CamCraft's `crates/`:

| Crate | What it does | Public API |
|---|---|---|
| `crates/camcraft-ncfacts` | Reads, checks and queries `ncfacts` v0 files ([format](ncfacts.md)) | `FactSet::load(dir)`, `FactSet::query(&Query)`, `parse_jsonl`, `Fact`, `Error` |
| `crates/camcraft-nclint` | Checks a posted program against the rule set of one control | `RuleSet::load(path)`, `RuleSet::builtin(control)`, `lint(program, &RuleSet) -> Vec<Finding>`; a `Finding` has `line`, `rule`, `severity`, `message` and the cited fact (`doc`, `page`, `fact`) |
| `crates/camcraft-clcheck` | Independent gouge and holder-collision check of posted simultaneous 4/5-axis toolpaths ([guide](clcheck-multiaxis.md)) | `multiaxis::catalog::run`, `multiaxis::check::run`, `multiaxis::program::read`, `multiaxis::kin::Kinematics`, `Error` |

All three are plain libraries (no binary, no Labs crate in their dependencies). `camcraft-nclint` ships seven rule sets as JSON inside the crate (`rules/*.json`); `camcraft-clcheck` ships a small sample case under `cases/` for its own tests.

## Check it first

`scripts/foldin-check.sh <empty-dir> [<ref>]` does the whole copy below in a throwaway clone and runs `cargo check`, `cargo clippy --all-targets -- -D warnings` and the tests of all three crates with CamCraft's own settings. The workflow [`nightly.yml`](../.github/workflows/nightly.yml) (the `foldin` job; CamCraftLabs#860 folded it from `foldin.yml`) runs it on every Labs PR that touches the crates, on `main`, and each night against CamCraft `main`. A red job means the crates would not drop in. The script also fails when CamCraft's `Cargo.lock` gains a package other than the three crates and the packages of [scripts/foldin-lock-allowlist.txt](../scripts/foldin-lock-allowlist.txt).

## Steps

1. **Issue.** Open a CamCraft issue "Fold in camcraft-nclint, camcraft-ncfacts and camcraft-clcheck from CamCraftLabs#10 and #23". Link those Labs issues and the Labs commit that you copy from (the fold-in job's last green run names it).
2. **Copy.** Copy the three directories `crates/camcraft-ncfacts`, `crates/camcraft-nclint` and `crates/camcraft-clcheck` from the Labs commit (without `target/`).
3. **Workspace.** Add `"crates/camcraft-nclint"`, `"crates/camcraft-ncfacts"` and `"crates/camcraft-clcheck"` to `members` in the root `Cargo.toml`. Nothing else in the root manifest changes for the first two crates: they use only `serde`, `serde_json` and `thiserror`, as `{ workspace = true }`, and these three are in CamCraft's `[workspace.dependencies]`. `camcraft-clcheck` also needs `parry3d` and `toml`; see the dependency questions below.
4. **Version.** The crates say `version = "0.1.0"` because the Labs workspace has no shared version. In CamCraft, change this line to `version.workspace = true` like the other crates (or keep 0.1.0 if you want an own version for them).
5. **Gate.** Run CamCraft's gate. `cargo clippy --all-targets -- -D warnings` and the tests are what the job runs; the remaining tiers are CamCraft's own.
6. **Decision file.** Copy `docs/decisions/10-foldin-crates.md` and `docs/decisions/23-multiaxis-catalog-foldin.md` to `docs/decisions/<CamCraft issue>-foldin-crates.md`, add a `## #<CamCraft issue> - Fold in camcraft-nclint, camcraft-ncfacts and camcraft-clcheck` heading above the Labs ones, and keep the `CamCraftLabs#N` references (this is the rule in the Labs [decisions README](decisions/README.md)). The Labs decision files that the crates build on are [1-nc-lint-pilot.md](decisions/1-nc-lint-pilot.md), [2-ncfacts-schema.md](decisions/2-ncfacts-schema.md), [7-nclint-lane.md](decisions/7-nclint-lane.md), [32-ncfacts-rename.md](decisions/32-ncfacts-rename.md) and [23-multiaxis-catalog-foldin.md](decisions/23-multiaxis-catalog-foldin.md).
7. **Docs.** Add `docs/ncfacts.md` (the file format) to CamCraft's `docs/` if the format is kept; the module comments point at it.
8. **PR.** Open the CamCraft PR under CamCraft's AGENTS.md, `Fixes` the CamCraft issue, and link back to CamCraftLabs#10.

## Dependencies for the maintainer to decide

| Dependency | Where | Status |
|---|---|---|
| `serde` (with `derive`) | all three crates | Already a CamCraft workspace dependency. No decision needed. |
| `serde_json` | all three crates | Already a CamCraft workspace dependency. No decision needed. |
| `thiserror` | all three crates | Already a CamCraft workspace dependency. No decision needed. |
| `parry3d` | `camcraft-clcheck` | **New direct dependency.** Shape-to-mesh distance and contact for the tool, holder, spindle body and fixtures. Apache-2.0/MIT, pure Rust; it brings the `glamx`/`simba`/`rstar` stack listed in the lock allowlist. |
| `toml` | `camcraft-clcheck` | **New direct dependency at 0.8.** The catalog cases and their triage records are TOML. CamCraft's lock has `toml` 1.x only indirectly, so 0.8 would be a second version in the tree. |
| `toml` | Labs `nc-lint` only, not in the first two fold-in crates | Not folded in. The Labs TOML rule files are the source that people edit, and JSON files are generated from them. |

No package is added to `Cargo.lock` except the three new crates and the packages of [scripts/foldin-lock-allowlist.txt](../scripts/foldin-lock-allowlist.txt); the fold-in job checks this.

## Questions for the maintainer

1. **Rule data format.** JSON (as folded in) or TOML (needs the `toml` dependency, above). JSON has no comments: the one-line notes in the TOML rule files do not carry over, only the `fact` and `source` fields do.
2. **Where the data lives.** `camcraft-ncfacts` loads a directory of `<control>.jsonl` files. The published data is in Labs `data/ncfacts/` and is not part of the crate. CamCraft may keep it in `assets/ncfacts/`, load it from a path in the user's settings, or fetch it at build time. This needs your decision before any CamCraft feature reads facts.
3. **Rule source of truth.** After fold-in, the JSON rule files in the crate and the TOML files in Labs must not both be edited by hand. Proposed: the crate's JSON becomes the source in CamCraft, and Labs `nc-lint` keeps reading TOML until it is switched to the crate (see 4).
4. **Duplicate engine in Labs.** Labs `nc-lint` still has its own copy of the engine (tokenizer, modal state, checks). Labs has a parity test that compares both on all seven rule sets. A later Labs PR can make `nc-lint` use `camcraft-nclint` and drop its copy; it was not done here because CamCraftLabs#34 changes the same files.
5. **Shared finding form.** Labs `findings` (CamCraftLabs#34, a user-facing finding with why, measured, limit and suggested fixes) is not part of this fold-in. `camcraft_nclint::Impact` is its four-step severity scale as a plain enum, so that a later `to_shared` conversion is a few lines. Whether `findings` itself moves into CamCraft is a separate question.
6. **Not folded in.** The nightly lane over CamCraft's goldens and catalog (CamCraftLabs#7), the `rs274` read-back and the CLI stay in Labs: they run an external GPL program in a container and walk a CamCraft checkout, and they are harness, not library. The example consumer test `crates/camcraft-nclint/tests/goldens.rs` is the library-side form of the lane: it lints CamCraft's top-level Fanuc-post goldens and seeds one fault.
7. **Golden paths.** That test finds the goldens at `../app/tests/golden/nc` from the crate. If CamCraft moves them, change `golden_dir()` there. With `CAMCRAFT_REQUIRE_GOLDENS` set, a missing directory fails the test (the fold-in job sets it); without it, the test skips, which is how it behaves in the Labs workspace.
8. **parry3d.** `camcraft-clcheck` needs parry3d for the multi-axis geometry check. Do you take `parry3d = "0.31"` and its transitive stack as a CamCraft workspace dependency (the allowlist names them), pin a different version, or keep the check in Labs until a geometry dependency is settled?
9. **toml.** `camcraft-clcheck` reads its catalog cases and triage records as TOML 0.8. CamCraft's lock has `toml` 1.x only indirectly. Do you add `toml = "0.8"` as a direct dependency, move the crate to `toml` 1.x, or change the case data format?

## What each step has been checked against

The fold-in job checks the copy, the workspace members, `cargo check`, `cargo clippy --all-targets -- -D warnings`, the tests (including the example consumer over CamCraft's goldens) and the lock file against CamCraft `main`. It does not run CamCraft's own gate tiers, its UI build or its release checks.
