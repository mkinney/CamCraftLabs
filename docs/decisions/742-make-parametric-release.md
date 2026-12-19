---
issue: 742
summary: "Make Parametric 0.1's release layout: the same files, workflow and tag guard as Moldability under `release/solidcraft-make-parametric/`; the release repository is mkinney/solidcraft-make-parametric (owner, 2026-12-19); nothing is published by the layout"
---

## CamCraftLabs#742 - Make Parametric 0.1: the release layout

Part 3 of the plugin; the scan is `742-make-parametric.md`, Apply is `742-make-parametric-apply.md`.

**Decided: the same release layout as Machinability and Moldability.**
`release/solidcraft-make-parametric/` holds `make-repo.sh` (writes the public repository's files
into an empty folder), `build-package.sh` (runs the crate's `package.sh` at the commit in
`source.toml`) and `repo/` (the release workflow, `ci/install-tools.sh`, `source.toml`, README,
CHANGELOG). The workflow is Moldability's with three lines changed (the comment, the build script
path and the release title), so it keeps the tag guard that `release/test_release_guard.py`
checks in every `release/*/repo` workflow.

**Decided (owner, 2026-12-19): the release repository** is
[mkinney/solidcraft-make-parametric](https://github.com/mkinney/solidcraft-make-parametric). The
README and `build-package.sh` name it. Before the first release:
- `plugin.json` must name it in `updates` (manifest.rs), and the plugin must be on the list in
  `release/solidcraft-machinability/plugins.py`; `742-make-parametric-workshop.md` covers both.
- `source.toml` has the all-zero commit, which the workflow refuses, until the release sets it.

**Dropped:** screenshots in the README. They need SolidCraft's window, which this job may not start;
the moldability README's pictures were taken by hand.
