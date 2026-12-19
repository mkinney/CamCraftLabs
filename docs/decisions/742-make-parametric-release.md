## CamCraftLabs#742 - Make Parametric 0.1: the release layout

Part 3 of the plugin; the scan is `742-make-parametric.md`, Apply is `742-make-parametric-apply.md`.

**Decided: the same release layout as Machinability and Moldability.**
`release/solidcraft-make-parametric/` holds `make-repo.sh` (writes the public repository's files
into an empty folder), `build-package.sh` (runs the crate's `package.sh` at the commit in
`source.toml`) and `repo/` (the release workflow, `ci/install-tools.sh`, `source.toml`, README,
CHANGELOG). The workflow is Moldability's with three lines changed (the comment, the build script
path and the release title), so it keeps the tag guard that `release/test_release_guard.py`
checks in every `release/*/repo` workflow.

**Not decided (owner): the release repository.** The brief says not to publish and not to create
a GitHub repository; the owner picks the repository later. Until then:
- `plugin.json` has no `updates` (manifest.rs); it must name the repository before the first release.
- the README says "paste the name of this repository" instead of naming one.
- `source.toml` has the all-zero commit, which the workflow refuses.
- the plugin is not added to `release/solidcraft-machinability/plugins.py` (the Workshop list), since
  it has no install address yet.

**Dropped:** screenshots in the README. They need SolidCraft's window, which this job may not start;
the moldability README's pictures were taken by hand.
