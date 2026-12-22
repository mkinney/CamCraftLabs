# Make Parametric: the SolidCraft plugin (CamCraftLabs#742)

Turns the typed-in numbers of a design into named parameters. What a user needs (install, use,
limits) is the release repository's README, kept here as
[`release/solidcraft-make-parametric/repo/README.md`](../release/solidcraft-make-parametric/repo/README.md).
The decisions: [scan, groups and names](decisions/742-make-parametric.md),
[Apply and the panel](decisions/742-make-parametric-apply.md),
[release layout](decisions/742-make-parametric-release.md),
[Workshop listing and pictures](decisions/742-make-parametric-workshop.md).

## Pieces

| Piece | Where |
|---|---|
| Plugin crate, its tests and its texts (`locales/en.json`) | `crates/make-parametric-plugin` |
| Package folder | `crates/make-parametric-plugin/package.sh <out>` |
| Icon of the ribbon button and the menu rows | `crates/make-parametric-plugin/icons/make-parametric.svg` |
| Headless pictures | `crates/make-parametric-plugin/ci/pictures.py` |
| Files of the release repository | `release/solidcraft-make-parametric/` |
| Release, Workshop file, rehearsal | `release/solidcraft-machinability/{publish,workshop,rehearse}.py` |
| CI | `.github/workflows/ci.yml` (the `make_parametric_plugin` lane; CamCraftLabs#860 folded it from `make-parametric-plugin.yml`) |

## Releasing

The same tool and steps as the other two plugins
([machinability-plugin-release.md](machinability-plugin-release.md)), with
`--plugin make-parametric`. Publishing is the owner's step: it pushes to the public repository
`mkinney/solidcraft-make-parametric` with the owner's account. That repository has its tag and
branch rulesets and a `release` environment.

Before the merge, CI rehearses the release on the pull request's own commit (`rehearse.py`): the
same build, tests, repository files and Workshop file, without the check that the commit is on
`main`, and with every command that writes to GitHub refused.

After the merge, with `gh` signed in to the owner's account, `solidcraft-cli` 0.67.0 or later and
`wasm-tools` on `PATH`, and Python 3.12 or later:

```sh
# The release notes are the version's section of the crate's changelog:
cargo run -q -p plugin-release -- notes --changelog crates/make-parametric-plugin/CHANGELOG.md --tag v0.1.1 > notes.md
# Check and prepare, push nothing:
python3 -I release/solidcraft-machinability/publish.py --plugin make-parametric --commit <main commit> --tag v0.1.1 --notes notes.md
# Then publish:
python3 -I release/solidcraft-machinability/publish.py --plugin make-parametric --commit <main commit> --tag v0.1.1 --notes notes.md --go
```

The script clones the repository, replaces its files with the reviewed ones, sets `source.toml`,
adds the dated changelog section, writes `solidcraft-workshop.json`, and with `--go` pushes `main`
and the tag, waits for the release workflow and checks the published zip. When it refuses with
"check the release by hand", compare the repository's tag, its `main` and its `source.toml` as
[machinability-plugin-release.md](machinability-plugin-release.md) says ("When a release stops
halfway").

After the release, install it the way a user does (**Preferences > Plugins > Install from URL…**,
`mkinney/solidcraft-make-parametric`) and run **Scan** and **Apply** on a design.

## Workshop listing

`publish.py` writes `solidcraft-workshop.json` for each release from the package's `plugin.json`:
id, name, version, minimum SolidCraft version and permissions (none). The category and tags are
`META["make-parametric"]` in `workshop.py`; the summary is the key `workshop.summary` of the
plugin's English catalog. The long description on the Workshop is the release repository's README.

The first listing is made by a signed-in person: **List from GitHub** on the Workshop's Publish
page, with `mkinney/solidcraft-make-parametric`, after the first release. Later releases are picked
up by the Workshop itself.

The Workshop has no icon field and takes no SVG (tangency-labs/workshop-docs `docs/manifest.md`,
"Pictures"): a card shows the cover. The plugin's icon is for SolidCraft's ribbon and menus.

## Pictures

`docs/images/01-plate-as-drawn.png` and `02-plate-after-the-change.png` are drawn
without SolidCraft's window. CI installs the package, runs Scan and Apply on the sample plate
(`designs/plate.json`), changes `plate_length` and `fillet_radius`, and has `solidcraft-cli
snapshot` draw both plates with one camera. The artifact `make-parametric-plugin` has them under
`pictures/`. To renew them, copy `pictures/docs/` over `release/solidcraft-make-parametric/repo/docs/`.

They show the part, not the panel. The panel is drawn only in SolidCraft's real window, so these
pictures need a desk session (CamCraftLabs#708), on the sample plate, with no account name, path or
private design in view:

| File (1200 x 900, below SolidCraft's top bar) | What to do | What it must show | Done |
|---|---|---|---|
| `docs/images/03-scanned-rows.png` | Open the plate, **Make Parametric**, **Scan** | The panel with its rows, the repeated ones ticked | Yes (SolidCraft 0.68.0) |
| `docs/images/04-rename-a-row.png` | Double-click `plate_length` | The small name form | Yes (SolidCraft 0.68.0) |
| `docs/cover.png` (was `docs/images/05-applied.png`) | Tick `plate_length`, **Apply**, set it to 140 mm in the parameter table | The longer plate, the panel's status line and the new parameters | Yes (SolidCraft 0.68.0) |
| `docs/images/06-install-from-github.png` (the dialog only) | Type the repository in the install dialog | The dialog with `mkinney/solidcraft-make-parametric` | After the release |
| `docs/images/07-nothing-to-approve.png` (the dialog only) | **Review package** | That the plugin asks for nothing | After the release |

03, 04 and the cover are in the template, in `EXTRAS` and in `template.rs`; 03 and 04 lead
`GALLERY` (the panel before the part, as the other two plugins show theirs), and all three are in
the README. 06 and 07 need the published
repository, so they are taken after the release.

`docs/cover.png`, the Workshop card's picture, is the panel after Apply, so that the card shows the
panel as the other two plugins' cards do (CamCraftLabs#742). It was a copy of `05-applied.png`;
the copy is gone, and the README and the Workshop page show `docs/cover.png` for that step, so the
Workshop does not show the same picture twice. A retake of that step replaces the cover.

Add each file to `EXTRAS` in `repo_files.py`, the 4:3 ones (1200 x 900 or larger) to `GALLERY` in
`workshop.py`, all of them to `crates/plugin-release/tests/template.rs` and to the README. A gallery
picture also gets its section on the Workshop's page, `repo/docs/workshop.md`, in the gallery's
order, with a one-sentence caption as its alt text
([machinability-plugin-release.md](machinability-plugin-release.md), "Page").
