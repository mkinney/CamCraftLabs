# Moldability: the mold checks as a SolidCraft plugin

The checks of [`mold check`](mold.md) inside SolidCraft (CamCraftLabs#371). The user's guide
(install, use, what each check means, limits) is the release repository's README, kept here as
[`release/solidcraft-moldability/repo/README.md`](../release/solidcraft-moldability/repo/README.md).
The decisions: [decisions/371-moldability-plugin.md](decisions/371-moldability-plugin.md).

## What it does

- **Moldability** on the **Inspect** tab of the ribbon (entry `check`, a job) opens a dialog: process,
  material, pull direction, parting plane height, texture depth and faces. The defaults are the
  CLI's (injection, PP, +Z, the lowest point of the part, no texture).
- The plugin exports the design to STEP in the approved folder, reads it with the web page's STEP
  reader, runs `mold::check`, names each finding's faces from SolidCraft's `model.faces` and draws
  the **Moldability** panel: status, settings and nominal wall, then each finding in short rows.
- A click on any row of a finding (entry `show`) selects and frames its faces. **Check again** checks
  with the saved settings; **Settings** (entry `settings`) opens the dialog again.
- A check from the panel that fails puts the reason and what to do in the panel and ends without
  error (SolidCraft drops the panel updates of a call that fails). A call from a script gets the
  error.
- The reply of `check` holds the whole result for a script or an agent: process, material, pull,
  parting, nominal wall, `rules` (rule id to count), `finding_count`, and each finding with its rule,
  severity, text, faces, row id and point.

## Code

| Piece | Where |
|---|---|
| Check, rows, reply, panel | `crates/moldability-plugin/src/{lib,report,options,failure}.rs` |
| Manifest (`plugin.json`) | `src/manifest.rs`, printed by `cargo run -p moldability-plugin --bin moldability-plugin-manifest` |
| WIT glue (wasm32 only) | `src/component.rs`, `src/component/panel.rs`; the WIT file is the machinability plugin's |
| Package folder | `crates/moldability-plugin/package.sh <out>`: the component, `plugin.json`, `tests/` with the cases of `package-tests/` and the designs made from `tools/mold-parts/{clean,draft,undercut,boss}.json` by SolidCraft headless |
| Install check | `crates/moldability-plugin/ci/install_check.py` |

## Tests

- `cargo test -p moldability-plugin`: every case of `data/mold/expected.json` on the part as SolidCraft
  exported it when `tools/mold-parts/make.sh` last ran (`data/mold/solidcraft/*.step`), through the
  plugin's reader, gives the expected findings and the same as the CLI's reader; face naming and
  selection; the dialog; the panel rows and the failed check; the manifest (id, repository, entries,
  commands, a package case per entry).
- `.github/workflows/moldability-plugin.yml`: the above; the same parts test again on fresh exports
  of every `tools/mold-parts/*.json` from the pinned SolidCraft (`MOLD_PARTS_STEP_DIR`, kept in the
  `moldability-plugin` artifact under `out/step`), so an older committed export cannot hide a wrong
  count; clippy on the wasm32 glue, the release
  repository's files, the package built by `release/solidcraft-moldability/build-package.sh`,
  `solidcraft-cli plugin check` and `plugin test --require-cases` (SolidCraft 0.60.2), the release
  zip made with `plugin-release package --repo mkinney/solidcraft-moldability` and tested on its own
  files, and the zip installed the way Install does, checking `draft.sc` and clicking its first
  finding.

## Releasing

The same tool and steps as the machinability plugin ([machinability-plugin-release.md](machinability-plugin-release.md)),
with `--plugin moldability`. Publishing is the owner's step: it pushes to a public repository with
the owner's account.

**Released:** [Moldability v0.1.0](https://github.com/mkinney/solidcraft-moldability/releases/tag/v0.1.0)
(2026-12-12), built from CamCraftLabs commit `20a4bdb` (the `source.toml` of the release
repository). The release has exactly one asset, `moldability-0.1.0.zip`; its `plugin.json` has
`id` `moldability`, `version` `0.1.0` and `updates.github` `mkinney/solidcraft-moldability`, so
SolidCraft installs and updates it from that repository. The `release` environment exists. The
steps below are kept for the next version.

Before the first tag, check the repository settings that
[decisions/376-release-from-main.md](decisions/376-release-from-main.md) asks for ("What the
workflow cannot do"). As read through the GitHub API on 2026-12-11, `mkinney/solidcraft-moldability` already has the
tag ruleset (`release_tags`: `v*`, creation, update and deletion restricted, repository admin may
bypass) and a `main` ruleset (no deletion, no force push), and it has **no** `release` environment.
The release job names that environment, and a first tag run would create it with no protection, so
create it first: Settings > Environments > New environment `release`, Required reviewers: the owner
("Prevent self-review" off), Deployment branches and tags: Selected > Ref type Tag, pattern `v*`.

Then, with `gh` signed in to the owner's account, SolidCraft's command line and `wasm-tools` on
`PATH`, Python 3.12 or later, and a notes file for the version:

```sh
printf -- '- First release: the mold checks (draft, undercuts, walls, corners, ribs, bosses; gravity casting) in a SolidCraft panel.\n' > notes.md
# Check and prepare, push nothing:
python3 -I release/solidcraft-machinability/publish.py --plugin moldability --commit <main commit> --tag v0.1.0 --notes notes.md
# Then publish:
python3 -I release/solidcraft-machinability/publish.py --plugin moldability --commit <main commit> --tag v0.1.0 --notes notes.md --go
```

For the first release, the repository `mkinney/solidcraft-moldability` was empty, so the run cloned
it; each run fills it with the reviewed files of `release/solidcraft-moldability/repo/` and the LICENSE, sets
`source.toml` and the changelog section, checks that only the allowed files are there with no
secret or local path, pushes `main` and the tag, waits for the release workflow and checks the
published release: exactly one asset, `moldability-0.1.0.zip`, with GitHub's digest. The
repository's `main` only ever gets files from a merged CamCraftLabs commit through this script.
The tag run waits for the owner's approval of the `release` job (the environment's reviewer).

A run that stops halfway is started again with the same command; the cases are in
[machinability-plugin-release.md](machinability-plugin-release.md) ("When a release stops
halfway"). When the script refuses with "check the release by hand", it points here.

After `v0.1.0` is out, check it the way a user gets it: **Preferences > Plugins > Install from
GitHub**, `mkinney/solidcraft-moldability`, then **Moldability** on the Inspect tab on a part. The
update path (one release to the next) runs with the second release: `publish.py --plugin
moldability` runs it itself, and on its own it is
`python3 -I release/solidcraft-machinability/dry_run.py mkinney/solidcraft-moldability v0.1.0 <new tag> --plugin moldability`
(without `--plugin moldability` it looks for the machinability plugin and fails).
