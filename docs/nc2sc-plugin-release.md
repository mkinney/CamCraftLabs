# Releasing the nc2sc SolidCraft plugin

The plugin opens a `.nc`, `.tap` or `.ngc` program in SolidCraft as the part that it cuts
(CamCraftLabs#1166, mkinney/nc2sc#22). What a user needs (install, options, limits) is the release
repository's README, kept here as
[`release/solidcraft-nc2sc/repo/README.md`](../release/solidcraft-nc2sc/repo/README.md). The decision:
[decisions/1166-nc2sc-release.md](decisions/1166-nc2sc-release.md).

The tools and the steps are those of the other plugins
([machinability-plugin-release.md](machinability-plugin-release.md)). One thing is different: **the
code is in [mkinney/nc2sc](https://github.com/mkinney/nc2sc)**, so a release has two commits.

| Commit | Of | What it gives | In `source.toml` |
|---|---|---|---|
| `--commit` | mkinney/nc2sc `main` | the plugin, its tests and its version | `commit` |
| `--labs-commit` | CamCraftLabs `main` | the release folder, the public repository's files, the release tool | `labs_commit` |

Both are full 40-character commits. `publish.py` and the release workflow refuse a commit that is not
on the `main` of its repository, and any other source repository: the name is fixed in `plugins.py`
(`SOURCES`) and in the workflow, and no option changes it.

## Pieces

| Piece | Where |
|---|---|
| Plugin crate, its cases and texts, `plugin/package.sh` | mkinney/nc2sc |
| Files of the release repository, `build-package.sh`, `make-repo.sh` | `release/solidcraft-nc2sc/` |
| Release notes, one file for each version | `release/solidcraft-nc2sc/notes/<version>.md` |
| Workshop summary, tags and gallery | `release/solidcraft-machinability/listings.py` |
| Release, source check, rehearsal | `release/solidcraft-machinability/{publish,source_repo,rehearse}.py` |
| Rehearsal in CI | `.github/workflows/plugin-release.yml`, job `nc2sc_rehearsal` |

## Before the first release

- mkinney/solidcraft-nc2sc needs the `release` environment with a reviewer and a branch rule, as
  mkinney/solidcraft-make-parametric has. On 2026-12-23 it had the two rulesets and no environment.
  Without it GitHub makes one with no protection when the workflow first runs.

## Each release

1. In mkinney/nc2sc, merge the change that raises `version` in `plugin/Cargo.toml`.
2. Here, add `release/solidcraft-nc2sc/notes/<version>.md` and set `NC2SC_COMMIT` and `NC2SC_VERSION`
   in `.github/workflows/plugin-release.yml`. CI then rehearses that release: it builds the package,
   runs the plugin's cases in SolidCraft headless, fills a copy of the release repository and writes
   the Workshop file. It keeps the result as the artifact `nc2sc-release-repo` and publishes nothing.
3. After the review and the merge, with `gh` signed in to the owner's account, `solidcraft-cli` 0.67.0
   or later and `wasm-tools` on `PATH`, Rust with the target `wasm32-unknown-unknown`, and Python 3.12
   or later:

```sh
# Check and prepare, push nothing:
python3 -I release/solidcraft-machinability/publish.py --plugin nc2sc --commit <nc2sc main commit> \
  --labs-commit <CamCraftLabs main commit> --tag v0.1.0 --notes release/solidcraft-nc2sc/notes/0.1.0.md
# Then publish: the same command with --go
```

When it stops halfway, run the same command again with the same two commits
([machinability-plugin-release.md](machinability-plugin-release.md), "When a release stops halfway").
When it refuses with "check the release by hand", compare the repository's tag, its `main` and both
commits of its `source.toml`.

After the release, install it the way a user does (**Preferences > Plugins > Install from URL…**,
`mkinney/solidcraft-nc2sc`) and open a program with **File > Open**.

## Rehearse on your own computer

The same as CI, on any CamCraftLabs commit. The nc2sc commit must be on its `main` here too:

```sh
python3 -I release/solidcraft-machinability/rehearse.py --plugin nc2sc --commit <nc2sc main commit> \
  --labs-commit "$(git rev-parse HEAD)" --tag v0.1.0 --notes release/solidcraft-nc2sc/notes/0.1.0.md \
  --out <new folder>
```

## Workshop listing

`publish.py` writes `solidcraft-workshop.json` from the package's `plugin.json`: id, name, version,
minimum SolidCraft version and permissions. The permission list is empty, and the CI rehearsal fails
when it is not. The category is `importers`. The About page is
[`docs/workshop.md`](../release/solidcraft-nc2sc/repo/docs/workshop.md) of the template.

The first listing is made by a signed-in person after the first release: **List from GitHub** on the
Workshop's Publish page, with `mkinney/solidcraft-nc2sc`. The Workshop picks up later releases itself.

## Pictures

The cover and the three gallery pictures are the ones of mkinney/nc2sc#143, 1200 x 900. They are
renders of designs that the plugin made, drawn headless by nc2sc's `plugin/ci/pictures.py` in its own
CI, with a caption. All come from nc2sc's public examples. To renew them, take the artifact
`plugin-pictures` of nc2sc's `Plugin` workflow and copy its files over
`release/solidcraft-nc2sc/repo/docs/`.

Pictures of the dialog, the part in the window and the import report need SolidCraft's real window.
The list of what to take is in mkinney/nc2sc#143. A new picture also goes into `GALLERY`
(`listings.py`) and `EXTRAS` (`repo_files.py`), into `crates/plugin-release/tests/template/nc2sc.rs`,
into the README, and gets its section in `docs/workshop.md`.
