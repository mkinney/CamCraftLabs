# Releasing the machinability SolidCraft plugin

How the plugin of CamCraftLabs#220 reaches SolidCraft users and gets its updates (CamCraftLabs#222).
The decision and its reasons: [decisions/222-plugin-release.md](decisions/222-plugin-release.md).
The nc2sc plugin, whose code is in another repository, takes a second commit:
[nc2sc-plugin-release.md](nc2sc-plugin-release.md).

## The pieces

| Piece | Where | What it does |
|---|---|---|
| Public repository | `mkinney/solidcraft-machinability` | Holds only the release: workflow, tool install script (`ci/install-tools.sh`: SolidCraft's command line and `wasm-tools`, pinned by digest), `source.toml`, README, changelog, license. Users install from its URL; SolidCraft checks it for updates |
| Its files | `release/solidcraft-machinability/repo/` here | Reviewed and tested here; `make-repo.sh <empty folder>` writes them, with this repository's LICENSE. The README's screenshots (`docs/images/`), the issue forms and the examples (`examples/`, CamCraftLabs#1643) ship here too, and the allowed-file set follows the template (CamCraftLabs#222) |
| `build-package.sh` | `release/solidcraft-machinability/` here | Runs at the released CamCraftLabs commit and calls the plugin crate's `package.sh` to write the package folder |
| `plugin-release` | `crates/plugin-release` here | `newer`: refuses a tag that is not newer than every published release. `package`: the release zip `machinability-X.Y.Z.zip` from the package folder, refused when the tag is not the manifest's version, `updates.github` is not the release repository, `min_host_version` is below 0.49.0 or the installer's limits are exceeded. `notes`: the changelog section. `check-release --stage draft\|published`: the release read as SolidCraft reads it, before and after it is published |
| `dry_run.py` | `release/solidcraft-machinability/` here | Install from URL and update from one release to the next, headless, in scratch folders |
| `publish.py`, `release_args.py`, `repo_files.py` | `release/solidcraft-machinability/` here | One release end to end: the checks below, then (with `--go`) create or update the repository, push the tag, wait for the workflow, check the release, and run the dry run from the previous release. It can be run again after a stop |
| `workshop.py` | `release/solidcraft-machinability/` here | Writes `solidcraft-workshop.json` for each release and checks it against the Workshop's rules (CamCraftLabs#558): see "Workshop listing" |

The release workflow, in order: the tagged commit is on the plugin repository's own `main` (first
step, before `source.toml` is read; GitHub runs the workflow file of the tagged commit, so a tag on a
side branch could bring an edited workflow) → `source.toml` names `mkinney/CamCraftLabs` (any other
repository is refused, and the checkout names CamCraftLabs itself) → source commit on CamCraftLabs
`main` → the tag is newer than every
published release → install SolidCraft's command line and `wasm-tools` (pinned, digests checked) →
build the package folder → `plugin-release package` → `solidcraft-cli plugin test --require-cases`
on the zip's own files plus the package's `tests/` (so a file the zip leaves out fails the test) →
`unzip -t` and `solidcraft-cli plugin check` on the zip → second job, the only one with write access,
in the `release` environment:
the tag is still newer → upload the tested zip to a **draft** release → `check-release --stage draft`
→ publish it as the latest release → `check-release --stage published`. A failing step publishes
nothing; a draft that fails its check stays a draft, which nobody can install.

The workflow's own checks cannot stop a tag whose commit carries an edited workflow; the repository
settings do (a tag ruleset and the `release` environment's reviewer). The settings to apply are in
[decisions/376-release-from-main.md](decisions/376-release-from-main.md).
`release/test_release_guard.py` (CI job `release-guard`) runs the first two steps against real git
repositories: a tag on a side branch and another source repository are refused.

## Each release: one command

Needs the plugin of CamCraftLabs#220 merged, with `crates/machinability-plugin/package.sh` and a
`plugin.json` that has `"id": "machinability"`,
`"updates": {"github": "mkinney/solidcraft-machinability"}`, `"min_host_version"` of 0.49.0 or later
and the release's `"version"`. The tag is that version: if the merged plugin is at 0.1.0, the first
release is `v0.1.0`, or a reviewed change raises the version to 1.0.0 first. Creating the repository
and publishing its stable releases are pre-approved on the issue
([comment](https://github.com/mkinney/CamCraftLabs/issues/222#issuecomment-7582791825)), on three
conditions that the script checks: only the release files in the repository; no secrets (it scans
every file for what tokens, private keys and local paths look like); the plugin test through
SolidCraft headless before each release.

With `gh` signed in to the owner's account, SolidCraft's command line and `wasm-tools` on `PATH`
(SolidCraft's with `--cli`), Python 3.12 or later (it needs `tarfile` extraction filters; it says so
on an older one) and a file with the changelog text for the version:

```sh
# Check and prepare, push nothing:
python3 -I release/solidcraft-machinability/publish.py --commit <main commit> --tag v1.0.0 --notes notes.md
# Then publish:
python3 -I release/solidcraft-machinability/publish.py --commit <main commit> --tag v1.0.0 --notes notes.md --go
```

Before it builds anything, it refuses a commit that is not on CamCraftLabs main and a tag that is not
newer than every published release (a fix for an older line would become the latest release and be
offered to every new install). A tag that is the latest published release is finished, not refused:
the run checks it again and runs the dry run (below). It builds the package from a snapshot of the
commit (no checkout is touched), packages it (manifest version = tag, `updates.github` = the plugin
repository), runs `solidcraft-cli plugin test --require-cases` on the zip's unpacked files plus the
package's `tests/` - the same files the workflow tests - and runs `plugin check`. It writes the
repository (first release) or clones it and replaces its files with the reviewed ones (later
releases; a file the template no longer has is removed, and the report names it), sets `source.toml`,
adds the `## [x.y.z]` changelog section and checks that only the allowed files are there, with no
secret or local path in them. The commit is made under the account's GitHub no-reply address. With
`--go` it then creates the public repository (first release) or pushes to it, pushes the tag, waits
for the release workflow, downloads the published zip and checks it against the digest GitHub lists.
From the second release on, it also runs the dry run below from the previous release to the new one.
Any failed step stops it, and the workflow publishes nothing unless its own tests pass.

### When a release stops halfway

Run the same command again, with the same `--commit` and the same notes (or no `--notes`: the
section is already there).

- **Stopped before the tag was pushed** (a build, a test or the main push failed): the tag is free
  and the run starts over. A changelog section that was pushed with the same text is kept.
- **The tag is pushed but there is no release** (the tag push succeeded, then the workflow failed or
  the script was stopped while it waited): the script checks that the repository it prepares is
  exactly the tagged commit, pushes nothing, runs the failed jobs of the tag's workflow again (or
  only watches a run that is still going) and goes on from there. This is for a failure that a new
  run can fix: a network error, a runner problem.
- **The release is published but the run stopped before its check or the dry run** (the workflow
  published the release, then the published check, the wait or the dry run failed): the same command
  sees that the tag is the latest published release, its tag is the repository's main commit and its
  `source.toml` names the same `--commit`, and with `--go` finishes the check and the dry run - it
  builds and pushes nothing; without `--go` it makes these read-only checks and stops. A tag pointing
  at another commit is refused: that is not a run that stopped after publishing, so check the release
  by hand. A `--commit` other than the one in the tag's `source.toml` is refused too (the tag is never
  moved), and `--notes` is not used: the published section stays.
- **A real fault in the release** (a failing plugin test, a wrong file): fix it in CamCraftLabs and
  release the next version. A pushed tag is never moved, so a run with another `--commit` or other
  notes for that tag is refused. The version stays unused, and its changelog section stays in the
  repository's `CHANGELOG.md`.
- **A draft release was left** (the draft check failed): it is not public. The workflow cannot
  re-create the release while the draft exists, so delete the draft in the repository's Releases
  page before the run is started again, or release the next version.

The steps by hand, if the script cannot be used:

### The Workshop file by hand

Both lists below need `solidcraft-workshop.json` in the release commit, before the tag: the Workshop
takes a release only when the file's `version` on the default branch is the new one ("Workshop
listing"). In a clean CamCraftLabs checkout at the commit that `source.toml` names, with the plugin
repository beside it, SolidCraft's command line and `wasm-tools` on `PATH`, and the release's tag:

```sh
tag=v1.0.0
work=$(mktemp -d)
sh release/solidcraft-machinability/build-package.sh "$work/package"
cargo run --locked -p plugin-release -- package --dir "$work/package" --tag "$tag" \
  --repo mkinney/solidcraft-machinability --out "$work/dist"
python3 -I release/solidcraft-machinability/workshop.py --repo ../solidcraft-machinability \
  --zip "$work/dist/machinability-${tag#v}.zip" --tag "$tag"
```

The last command writes the file from the zip's `plugin.json` and checks it against the Workshop's
rules; it stops when the zip is not the tag's version. It lists the cover and the gallery pictures
(`docs/cover.png`, `GALLERY` in `listings.py`) that the repository has, so copy them from
`release/solidcraft-machinability/repo/` first if they are missing or have changed. The zip is only read: the release workflow builds and publishes its own.

### First release by hand

1. Create the repository and fill it:

   ```sh
   sh release/solidcraft-machinability/make-repo.sh ../solidcraft-machinability
   # solidcraft-workshop.json: run the commands of "The Workshop file by hand" here, with tag=v1.0.0
   cd ../solidcraft-machinability
   # source.toml: commit = the CamCraftLabs main commit that has the plugin at 1.0.0
   # CHANGELOG.md: add "## [1.0.0]" with the first release's notes
   git init -b main && git add . && git commit -m "Release workflow for the machinability plugin"
   gh repo create mkinney/solidcraft-machinability --public --source . --push \
     --description "Machinability rating for SolidCraft (plugin releases)"
   ```

2. Optional, before the tag: Actions > release > Run workflow on branch `main` with tag `v1.0.0`
   builds and tests everything and publishes nothing. A run on a commit that is not on `main` is
   refused (CamCraftLabs#376).
3. `git tag v1.0.0 && git push origin v1.0.0`. The workflow publishes the release when every check
   passes.
4. Screenshots for the README: they ship in the template (`repo/docs/images/`), reviewed here and
   copied by every publish; take new ones in the desktop app (below) when the plugin's screens
   change, and commit them here with the next release.

### Later releases by hand

1. In CamCraftLabs, merge the change that raises `version` in the plugin's `plugin.json`.
2. In the plugin repository, set `commit` in `source.toml` to that merge commit and add the
   `## [x.y.z]` section to `CHANGELOG.md`.
3. Write `solidcraft-workshop.json` again with the commands of "The Workshop file by hand", with
   `tag=vx.y.z`: the old file still has the old `version`, and the Workshop would not list the release.
4. Commit the changed files and push `main`.
5. Push the tag `vx.y.z`.

## Workshop listing

The [SolidCraft Workshop](https://workshop.solidcraft.io) lists a plugin from `solidcraft-workshop.json`
at the root of the release repository's default branch (the rules: `docs/manifest.md` in
tangency-labs/workshop-docs, and [workshop.solidcraft.io/docs/publishing](https://workshop.solidcraft.io/docs/publishing)).
`publish.py` replaces every file of the release repository with the reviewed ones, so a file added
there by hand would be deleted by the next release and the Workshop would stop updating
(CamCraftLabs#558). The release therefore **writes the file itself** (`workshop.py`), for both plugins
(`--plugin moldability` too), and the repository's file is never edited by hand (a release without
`publish.py` runs `workshop.py` itself: "The Workshop file by hand"):

| Field | Where it comes from |
|---|---|
| `id`, `name` | the `plugin.json` inside the release zip |
| `version` | the tag, without the `v`; the check refuses any other value |
| `min_app_version` | `plugin.json`'s `min_host_version` |
| `licence` | `Apache-2.0` (this repository's LICENSE) |
| `permissions` | `runtime.permissions`: each `command_groups` entry as `commands:<group>`, a file grant that reads as `files:read` and one that writes as `files:write`, then `clock`, `settings`, `input_folder` when set. A network permission is refused, and so is one with no Workshop name (add its mapping to `workshop.py` first) |
| `summary`, `category`, `tags` | `META` in `listings.py`, per plugin: they began as the first listings (commits 4a66fe4 and 3ea625e in the plugin repositories) and name the current kinds of check since CamCraftLabs#708; each plugin has all 10 tags. A change of text is a change of that file here |
| `description` | `META` in `listings.py`: `docs/workshop.md`, the Workshop's own page (below) |
| `files` | the release zip as `package` (`"asset"`: the file the release has, so no path), then the cover as `image` when the template ships `docs/cover.png`, then each gallery picture of `GALLERY` in `listings.py` that the template ships, as `image`, in that order |

The file is in the allowed-file set (`CORE`) and `only_allowed` checks it before anything is
committed: no key the Workshop does not know (it answers `Unrecognized key`), `tags` up to 10 of
lowercase letters, digits and dashes (30 characters at most), `summary` one line of 4 to 160
characters, the version equal to the tag, known permissions and no network, one `package`, every
listed `path` in the repository, at most 20 `files`, each listed picture a 4:3 PNG of 1200 x 900 or
larger, and the description page as below. It is written in the layout of the
guide's example, so the text of the first two hand-made files comes out byte for byte (test:
`test_workshop.py`).

**Cover.** The Workshop shows the first `image` as the card's picture, and a plugin without one has
no cover. The cover is the template's `docs/cover.png`: 1200 x 900, from a SolidCraft screenshot of
the plugin's panel on a sample part (the repository's own demo part), with no private part and no
SolidCraft logo (the top bar is cropped away). Machinability's is its panel with the sharp-corner
finding marked on the demo part. The README shows the examples in its place (CamCraftLabs#1643).
Replace it with a new 4:3 screenshot when the panel changes.

**Gallery.** The Workshop shows the other `image` entries, in the order listed, as the plugin page's
gallery. Each is a 4:3 PNG of the template, 1200 x 900 or larger (the Workshop crops cards to 4:3),
with no SolidCraft logo, private part, path or name in view. Machinability's are
`docs/images/05-rated-score-and-findings.png`, `07-apply-fix-result.png` and
`08-clean-part-no-problems.png`: the window below the top bar and ribbon, scaled to 1200 x 900
(SolidCraft 0.68.0, plugin v0.4.0, CamCraftLabs#708). The `workshop-05`, `-07` and `-08` copies are
gone: they were the same bytes, and the README's names were not listed, so the Workshop showed no
picture of a README page. Moldability's gallery is four of its README pictures, which are 1200 x
900 already ([moldability-plugin.md](moldability-plugin.md)). A new picture is a file in the
template, its name in `GALLERY` and in `EXTRAS` (`repo_files.py`), a section of the page below, and
in the list of `crates/plugin-release/tests/template.rs`.

**Page.** The About tab of the listing is `description`: `docs/workshop.md` of each template
(`workshop.DESCRIPTION`), a short page written for the Workshop, while the README stays the full
manual. It has one opening paragraph (what the plugin does and where its button is), the cover,
then one `##` section per feature with exactly one picture each, whose alt text is a one-sentence
caption of what is in the frame, an `## Install` section (what the plugin asks for and what it
does not), and absolute links to the README, the sibling plugins and the issues. `check_repo`
refuses a page that shows a picture `files` does not list, does not show a listed one, shows them
in another order, or has a link that is not an absolute `https://` address (the Workshop does not
resolve relative links), and a page over 200 KB. It claims no translation: SolidCraft does not yet
tell a plugin the interface language.

The file is read at the tag, so it ships in the release commit. The Workshop then lists the new
version by itself (about every 30 minutes, from the latest release); `version` in the file on `main`
is the tag because both come from the same run.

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

- The release is tested with the SolidCraft of `tools/solidcraft-cli/pin.env` (Linux, headless) and built with `wasm-tools` 1.243.0.
  Every plugin is tested with that one version, and it is the oldest that each plugin takes. A newer one is a
  change of `pin.env`; the workflow `solidcraft-newest.yml` opens an issue with its lines (CamCraftLabs#1338).
- The update dry run from `v0.1.0` to `v0.2.0` ran headless on 2026-12-11 with SolidCraft's command
  line 0.61.0 and passed: `v0.1.0` installed from its release URL and updated to 0.2.0, in scratch
  folders (CamCraftLabs#222, item 4).
- The draft check reads the sha256 digest GitHub lists for the draft's asset. Checked on
  2026-12-11 (UTC) with a throwaway draft in `mkinney/solidcraft-machinability` (deleted again):
  GitHub lists the digest and it equals the uploaded file, so the draft is checked with the digest
  before anything goes public (CamCraftLabs#222).
- SolidCraft's plugin API is still being built (bherbruck/solidcraft#1221); a plugin built for one
  capability version may need a new release when SolidCraft moves on.
