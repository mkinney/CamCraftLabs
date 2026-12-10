# Releasing the machinability SolidCraft plugin

How the plugin of CamCraftLabs#220 reaches SolidCraft users and gets its updates (CamCraftLabs#222).
The decision and its reasons: [decisions/222-plugin-release.md](decisions/222-plugin-release.md).

## The pieces

| Piece | Where | What it does |
|---|---|---|
| Public repository | `mkinney/solidcraft-machinability` | Holds only the release: workflow, CLI install script, `source.toml`, README, changelog, license. Users install from its URL; SolidCraft checks it for updates |
| Its files | `release/solidcraft-machinability/repo/` here | Reviewed and tested here; `make-repo.sh <empty folder>` writes them, with this repository's LICENSE |
| `build-package.sh` | `release/solidcraft-machinability/` here | Runs at the released CamCraftLabs commit and calls the plugin crate's `package.sh` to write the package folder |
| `plugin-release` | `crates/plugin-release` here | `package`: the release zip `machinability-X.Y.Z.zip` from the package folder, refused when the tag is not the manifest's version, `updates.github` is not the release repository, `min_host_version` is below 0.49.0 or the installer's limits are exceeded. `notes`: the changelog section. `check-release`: the published release read as SolidCraft reads it |
| `dry_run.py` | `release/solidcraft-machinability/` here | Install from URL and update from one release to the next, headless, in scratch folders |
| `publish.py` | `release/solidcraft-machinability/` here | One release end to end: the checks below, then (with `--go`) create or update the repository, push the tag, wait for the workflow, check the release, and run the dry run from the previous release |

The release workflow, in order: source commit on CamCraftLabs `main` → build the package folder →
`solidcraft-cli plugin test --require-cases` → `plugin-release package` → `unzip -t` and
`solidcraft-cli plugin check` on the zip → publish (second job, the only one with write access) →
`plugin-release check-release`. A failing step publishes nothing.

## Each release: one command

Needs the plugin of CamCraftLabs#220 merged, with `crates/machinability-plugin/package.sh` and a
`plugin.json` that has `"id": "machinability"`,
`"updates": {"github": "mkinney/solidcraft-machinability"}`, `"min_host_version"` of 0.49.0 or later
and the release's `"version"`. Creating the repository and publishing its stable releases are
pre-approved on the issue
([comment](https://github.com/mkinney/CamCraftLabs/issues/222#issuecomment-7582791825)), on three
conditions that the script checks: only the release files in the repository, no secrets, the plugin
test through SolidCraft headless before each release.

With `gh` signed in to the owner's account, SolidCraft's command line on `PATH` (or `--cli`) and a
file with the changelog text for the version:

```sh
# Check and prepare, push nothing:
python3 -I release/solidcraft-machinability/publish.py --commit <main commit> --tag v1.0.0 --notes notes.md
# Then publish:
python3 -I release/solidcraft-machinability/publish.py --commit <main commit> --tag v1.0.0 --notes notes.md --go
```

It refuses a commit that is not on CamCraftLabs main and a tag the repository already has. It builds
the package from a snapshot of the commit (no checkout is touched), runs
`solidcraft-cli plugin test --require-cases`, packages it (manifest version = tag, `updates.github` =
the plugin repository) and runs `plugin check`. It writes the repository (first release) or clones it
and copies the reviewed files over it (later releases), sets `source.toml`, adds the
`## [x.y.z]` changelog section and checks that only the allowed files are there. The commit is made
under the account's GitHub no-reply address. With `--go` it then creates the public repository (first
release) or pushes to it, pushes the tag, waits for the release workflow, downloads the published zip
and checks the release as SolidCraft reads it. From the second release on, it also runs the dry run
below from the previous release to the new one. Any failed step stops it, and the workflow publishes
nothing unless its own tests pass.

The steps by hand, if the script cannot be used:

### First release by hand

1. Create the repository and fill it:

   ```sh
   sh release/solidcraft-machinability/make-repo.sh ../solidcraft-machinability
   cd ../solidcraft-machinability
   # source.toml: commit = the CamCraftLabs main commit that has the plugin at 1.0.0
   # CHANGELOG.md: add "## [1.0.0]" with the first release's notes
   git init -b main && git add . && git commit -m "Release workflow for the machinability plugin"
   gh repo create mkinney/solidcraft-machinability --public --source . --push \
     --description "Machinability rating for SolidCraft (plugin releases)"
   ```

2. Optional, before the tag: Actions > release > Run workflow with tag `v1.0.0` builds and tests
   everything and publishes nothing.
3. `git tag v1.0.0 && git push origin v1.0.0`. The workflow publishes the release when every check
   passes.
4. Screenshots for the README: install the release in the desktop app (below), and add the ribbon
   button, the panel with a rated part and the install review screen to the README with the next
   commit.

### Later releases by hand

1. In CamCraftLabs, merge the change that raises `version` in the plugin's `plugin.json`.
2. In the plugin repository, set `commit` in `source.toml` to that merge commit and add the
   `## [x.y.z]` section to `CHANGELOG.md`; commit.
3. Push the tag `vx.y.z`.

## Dry run (after two releases exist)

`publish.py --go` runs it after the second and each later release. By hand, headless, with SolidCraft's command line on `PATH`; nothing outside scratch folders is touched:

```sh
python3 -I release/solidcraft-machinability/dry_run.py mkinney/solidcraft-machinability v1.0.0 v1.0.1
```

It checks: the repository URL reviews the newest release; `v1.0.0` installs from its release URL;
`v1.0.1` installs over it and the installed version becomes 1.0.1.

By hand in the desktop app (SolidCraft 0.49 or later), for the update offer on the card:

1. **Preferences > Plugins > Install from URL…**, paste `mkinney/solidcraft-machinability@v1.0.0`,
   **Review package**, **Install**.
2. Restart SolidCraft (the update check runs at start). The plugin's card shows
   **Update to 1.0.1**; choose it, review, **Update**. The card shows 1.0.1.

## Limits

- The release is tested with SolidCraft 0.60.2 (Linux, headless). A newer SolidCraft is a change of
  `VERSION` and `SHA256` in `repo/ci/install-solidcraft-cli.sh`.
- SolidCraft's plugin API is still being built (bherbruck/solidcraft#1221); a plugin built for one
  capability version may need a new release when SolidCraft moves on.
