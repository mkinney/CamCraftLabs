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
  exports it (`data/mold/solidcraft/*.step`), through the plugin's reader, gives the expected
  findings and the same as the CLI's reader; face naming and selection; the dialog; the panel rows
  and the failed check; the manifest (id, repository, entries, commands, a package case per entry).
- `.github/workflows/moldability-plugin.yml`: the above, clippy on the wasm32 glue, the release
  repository's files, the package built by `release/solidcraft-moldability/build-package.sh`,
  `solidcraft-cli plugin check` and `plugin test --require-cases` (SolidCraft 0.60.2), the release
  zip made with `plugin-release package --repo mkinney/solidcraft-moldability` and tested on its own
  files, and the zip installed the way Install does, checking `draft.sc` and clicking its first
  finding.

## Releasing

The same tool and steps as the machinability plugin ([machinability-plugin-release.md](machinability-plugin-release.md)),
with `--plugin moldability`. With `gh` signed in to the owner's account, SolidCraft's command line and
`wasm-tools` on `PATH`, Python 3.12 or later, and a notes file for the version:

```sh
# Check and prepare, push nothing:
python3 -I release/solidcraft-machinability/publish.py --plugin moldability --commit <main commit> --tag v0.1.0 --notes notes.md
# Then publish:
python3 -I release/solidcraft-machinability/publish.py --plugin moldability --commit <main commit> --tag v0.1.0 --notes notes.md --go
```

The repository `mkinney/solidcraft-moldability` exists and is empty, so the first run clones it,
fills it with the reviewed files of `release/solidcraft-moldability/repo/` and the LICENSE, sets
`source.toml` and the changelog section, checks that only the allowed files are there with no
secret or local path, pushes `main` and the tag, waits for the release workflow and checks the
published release: exactly one asset, `moldability-0.1.0.zip`, with GitHub's digest. The
repository's `main` only ever gets files from a merged CamCraftLabs commit through this script.
