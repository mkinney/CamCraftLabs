---
issue: 860
summary: "the 29 workflow files fold into five (ci.yml, nightly.yml, labs-site.yml, plugin-release.yml, support-intake.yml): the required check `rust` keeps its name, every lane keeps its triggers and paths through a `changes` job and the lists in scripts/workflows/lanes.py (tested against the workflows), one shared rust-cache key for the Rust builds, the Pages deploy and the nc-lint release move to labs-site.yml and plugin-release.yml and publish the same output"
---

## CamCraftLabs#860 - CI: fold the 29 workflows into a few

**Decided.** The 29 workflow files fold into five: `ci.yml` (the required check
`rust`, the jobs that run on every pull request and push, and the per-tool
lanes), `nightly.yml` (the lanes that check against CamCraft, the stale-PR
pass, and the same lanes on pull requests that touch them), `labs-site.yml`
(the Cloudflare Pages deploy, moved from `ci.yml`, plus the DreamHost jobs),
`plugin-release.yml` (the plugin release tooling plus the nc-lint release
jobs, moved from `nclint-release.yml`) and `support-intake.yml` (unchanged).
The job results feed (`job-results.yml`, `scripts/jobs/report.py`) went away
in #859 before this fold, so nothing here subscribes to the workflow names.

A workflow cannot filter one job by path, so each folded workflow has a
`changes` job: it lists the files the event changed and prints one boolean per
lane; every lane job starts with `if: needs.changes.outputs.<lane> == 'true'`.
The path lists live in `scripts/workflows/lanes.py` and the list modules beside it
(`lanes_ci.py`, `lanes_nightly.py`, `lanes_release.py`, one per folded workflow, merged
by `lanes.py`), the ones each lane's own workflow file had before the fold.
`scripts/workflows/test_lanes.py` holds the
fold to that promise: the `paths:` lists of `nightly.yml` and
`plugin-release.yml` must stay exactly the unions of the registry, every lane
must be an output of its workflow's `changes` job, and every job of a lane must
carry its gate. A lane's reference to its own old workflow file now names the
workflow that holds it, so editing the defining file re-runs what it defines.

Those tests compare the new workflows with the new registry, so a path lost
from both could not show (review of PR #875: `gcode-rebuild-lane.yml` had lost
`crates/machinability-web/src/**` on pull requests, and `machinability-plugin.yml`
had lost `crates/findings/**` on pull requests and pushes; both are restored).
`scripts/workflows/test_old_contracts.py` therefore holds the registry to the
ORIGINAL contracts: a fixture of the `on:` block of every workflow file before
the fold (copied from the parent of the fold commit). For each old path glob of
each event, a change of one matching file must start the lane in `decide()`
and pass the `paths:` filter of the workflow that holds it; every old push
branch, tag, schedule and dispatch must still reach the lane; and every old file
must be a lane or a file kept whole. An audit of all 29 old files with that
fixture found no other omission.

One shared cache key for the Rust builds: `.github/actions/rust-cache` caches
the cargo registry, the git dependencies and the workspace `target` under
`rust-<os>-<hash of Cargo.lock>`, and every Rust job of the workspace uses it,
so a tool job does not rebuild the dependencies from cold. The two jobs that
build their own workspace keep their own cache: `never-crash` (its harness
over a CamCraft clone) and the `machinability_reader` job (crates/machinability-sc,
with its tuned Swatinem cache).

The old-to-new mapping (old file: new place; the job name in the new file):

- `ci.yml` keeps: `rust` (the required check, name unchanged), `machinability-step`,
  `ncfacts-extract`, `camcraft-audit-pilot`, `mutation`, `release-guard`,
  `workflow-pins`, `support`, `site` (the build-only check; its `pages` job moved out).
- `hygiene.yml` -> `ci.yml`: `hygiene` (runs on every pull request and push, as before).
- `machinability-plugin.yml` -> `ci.yml`: `machinability_plugin`.
- `machinability-web.yml` -> `ci.yml`: `machinability_reader`, `machinability_page`,
  `machinability_browsers`.
- `make-parametric-plugin.yml` -> `ci.yml`: `make_parametric_plugin`, `parameter-return`, `corpus`.
- `moldability-plugin.yml` -> `ci.yml`: `moldability_plugin`.
- `moldability-web.yml` -> `ci.yml`: `moldability_page`.
- `nclint-web.yml` -> `ci.yml`: `nclint_page`.
- `postcheck-web.yml` -> `ci.yml`: `postcheck_page`.
- `docs-i18n.yml` -> `ci.yml`: `docs-i18n`.
- `docs-i18n-pilot.yml` -> `ci.yml`: `pilot`.
- `cl-check-indexed.yml` -> `ci.yml`: `indexed`.
- `gcode-rebuild-lane.yml` -> `ci.yml`: `gcode_rebuild`.
- `mold-make-lane.yml` -> `ci.yml`: `mold_make`.
- `postcheck-lane.yml` -> `ci.yml`: `postcheck_lane`.
- `interpreter-isolation.yml` -> `ci.yml`: `isolation`.
- `schema-fingerprint-lane.yml` -> `ci.yml`: `schema_fingerprint`.
- `nclint-lane.yml` -> `nightly.yml`: `lint`, `readback`, `grbl-readback`.
- `nc-sim-lane.yml` -> `nightly.yml`: `nc_sim`.
- `offset-check-lane.yml` -> `nightly.yml`: `offset_check`.
- `clcheck-multiaxis-lane.yml` -> `nightly.yml`: `multiaxis`.
- `never-crash.yml` -> `nightly.yml`: `short`, `fuzz`, `long`.
- `foldin.yml` -> `nightly.yml`: `foldin`.
- `stale-prs.yml` -> `nightly.yml`: `stale`.
- `nclint-release.yml` -> `plugin-release.yml`: `build`, `release`.
- `plugin-release.yml` keeps `tooling`; `labs-site.yml` keeps `deploy` and `redirect`
  and gains `pages` (from `ci.yml`); `support-intake.yml` is unchanged.

**Why.** A PR showed a long list of checks from 29 files, and many built the
same crates again from cold. Five files with the gates above keep every check
on the triggers and paths it had, and the shared cache removes the cold rebuilds.

**Changes a reader must know.**

- The nightly lanes share one clock, 03:41 UTC (the old files staggered them at
  03:23, 03:41, 03:53, 04:17 and 06:17; a workflow has one schedule). The
  stale-PR pass moved from 06:17 to the nightly run.
- The manual runs merged: `workflow_dispatch` on `ci.yml` runs every ci lane
  (with a `camcraft_ref` input for the lanes that read CamCraft), and on
  `nightly.yml` every nightly lane. A lane no longer has a dispatch of its own.
- The Pages deploy now runs when a push to `main` changes a site path (the
  `paths:` filter of `labs-site.yml`), not on every push to `main`; a push that
  changes no site path would have published the same build again. What the
  deploy publishes is unchanged: the same `scripts/site/build.sh` output with
  the same remapped paths, staged the same way. The `pages` job builds the site
  itself now (it deployed the artifact of the `site` job of `ci.yml` before);
  the `site` job stays the build-only check of every pull request and push.
- Every site update is still deployed (review of PR #875). Before the fold the
  `pages` job ran on every push to `main`, so a newer push always brought a
  run that deployed. Now a push A that changes the site, followed by a push B
  that changes no site path (for example only `docs/fold-in.md`), leaves B
  without a run of `labs-site.yml`, and A's "only the newest commit" check
  would have skipped too. The check now asks GitHub for the comparison of
  A with the head (`gh api .../compare/A...head`) and `scripts/site/site_newer.py`
  matches its files against the push `paths:` of `labs-site.yml`: a match
  means a newer run exists, so A skips (as in #540); no match means the head
  builds the same site, so A deploys. An answer it cannot be sure of (an API
  error, a head that is not ahead of A, a file list that GitHub cut at 300)
  stops the job red: nothing is deployed on a guess, and a run by hand
  deploys. `scripts/site/test_pages_order.py` runs the step with both pushes;
  `scripts/site/test_site_newer.py` tests the matcher.
  Dropped for this: removing the `paths:` filter of the push trigger (simplest,
  but it starts the 120-minute DreamHost `deploy` job on every push to `main`,
  and the workflow-level concurrency group replaces a waiting run with the
  next one, so a waiting site run could be replaced by a run whose own gate
  would then have to know the earlier change: the same question again); a
  `git diff` in the job (it needs the history up to the head, which a
  checkout without credentials cannot fetch later).
- The nc-lint release keeps its tag `nc-lint-v*`, its guard, its `release`
  environment and its archives; the jobs moved into `plugin-release.yml` and
  `release/release_rules.py` points at the new file. The plugin release
  tooling job does not run on a tag push.
- The fold-in dispatch input `ref` became `camcraft_ref`, the name the other
  lanes use.
- `ci.yml` is longer than the 400-line rule of `AGENTS.md`; that rule is for
  source files, and a workflow is data. The alternative - splitting the lanes
  back out - is what this issue removed.

**Dropped.** Keeping the lanes as separate workflow files with path filters
(the status quo: 29 files, the long check list, cold rebuilds). A
`dorny/paths-filter` action for the gates (a new pinned dependency; the git
diff in `lanes.py` does the same with what the repository already uses).
`Swatinem/rust-cache` for every job (it stays only for the machinability-sc
workspace, whose cache is tuned to that workspace; the shared key above is the
one the issue asks for).

**Cost to change.** Adding a lane means one entry in the list module of the folded
workflow it joins (`lanes_ci.py`, `lanes_nightly.py` or `lanes_release.py`; events and
paths), one job with its gate in the workflow that holds it, and
one row in the mapping above; the tests fail when the workflow lists and the
registry drift apart. Undoing the fold means restoring the 24 removed files
from the history before this PR.
