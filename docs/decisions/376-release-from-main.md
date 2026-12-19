---
issue: 376
summary: "release workflows publish only from main: the first step after a full checkout refuses a commit that is not on the repository's own `main` (plugin release workflow and nc-lint's `release` job); the plugin source repository is hard-coded `mkinney/CamCraftLabs`; every job with write access runs in the `release` environment; `release/test_release_guard.py` (CI `release-guard`, every PR, every `release/*/repo/` workflow) shows a side-branch tag refused; the tag rulesets and environment protection are the owner's, listed in the file"
---

## CamCraftLabs#376 - release workflows publish only from main

**Decided.** Every release workflow refuses, as its first step after a full checkout, a commit that
is not on its own repository's `main` (`git merge-base --is-ancestor "$SHA" refs/remotes/origin/main`;
no `main` at all is refused too). This covers the plugin release workflow
(`release/solidcraft-machinability/repo/.github/workflows/release.yml`, the copy that
`publish.py` pushes to `mkinney/solidcraft-machinability`) and the `release` job of
`.github/workflows/nclint-release.yml`. In the plugin workflow the source repository is
hard-coded: `source.toml` must say `repository = "mkinney/CamCraftLabs"`, anything else is refused,
and the source checkout names `mkinney/CamCraftLabs` itself instead of reading it from
`source.toml`. Each job that has `contents: write` runs in the GitHub environment `release`.
`release/test_release_guard.py`, run in the CI job `release-guard` on every pull request, runs the
guard step of each workflow against real git repositories (a tag on main and on an older main
commit pass; a tag on a side branch is refused; no `main` is refused) and the `source.toml` step
(another repository is refused). It checks that all guard steps are identical, that the guard is
the second step after a `fetch-depth: 0` checkout, and that every job with write access is in the
`release` environment behind a guarded job. It finds every `release/*/repo/` workflow by itself,
so a new plugin release folder (the moldability one of CamCraftLabs#375) fails CI until it has
the same guard. The rules are one checker, `problems()` in `release/release_rules.py`; it reads the
workflow without its YAML comments and counts any `<scope>: write` or `write-all` as a writer. The
checker itself is tested on edited copies of the machinability workflow
(no guard, the guard after `source.toml`, a shallow checkout, a writer outside `release`, another
source repository, and the pre-#376 form, which the moldability copy on #375 still had): each one
fails. A tag on a history that shares no commit with `main` is refused as well. In the plugin
workflow the guard is in the `build` job, so a manual run (`workflow_dispatch`) on a commit that is
not on `main` is refused too; the repository README says to run it on `main`. (A branch whose head
is already on `main` passes, and a branch that edits the workflow can drop the guard; a manual run
publishes nothing either way, because the `release` job runs only on a tag push.)

**Why.** GitHub runs the workflow file of the tagged commit. A tag on a commit that is not on
`main` can carry an edited workflow that skips the checks and publishes any zip with the job's
write token (audit S1 in the issue). `source.toml` could name another repository (audit S2).

**Dropped.** A guard in the nc-lint `build` jobs: they build with a read-only token and publish
nothing, and would need a full-history checkout on every pull request. A separate guard script file
in the plugin repository: the owner's allowed file list for that repository
(`repo_files.ALLOWED`, CamCraftLabs#222) has no room for it without a new approval, so the step is
inline and the test extracts and runs it. A deployment rule of "main only" for the environment: a
tag run deploys from the tag's ref, not from `main`, so the rule below names the tag pattern.

**What the workflow cannot do.** The guard lives in the workflow file it protects; a tag on a
commit whose workflow drops the guard is not stopped by it. Only the repository settings stop that.
These are the owner's to apply (the issue: "Fix (owner, repo settings, not agents)"):

1. **Tag ruleset**, on `mkinney/solidcraft-machinability`, `mkinney/solidcraft-moldability` and
   `mkinney/CamCraftLabs`: Settings > Rules > Rulesets > New ruleset > New tag ruleset.
   - Ruleset name: `release tags`. Enforcement status: Active.
   - Bypass list: Repository admin (the owner), "Always allow". `publish.py` pushes the tag with the
     owner's login, so it still works; the workflows only read an existing tag
     (`gh release create --verify-tag`).
   - Target tags: Include by pattern `v*` (the two plugin repositories) or `nc-lint-v*`
     (CamCraftLabs).
   - Rules: Restrict creations, Restrict updates, Restrict deletions.
2. **Environment `release`**, in the same three repositories: Settings > Environments > New
   environment, name `release` (a first tag run creates it with no protection, so create it before
   the next tag).
   - Required reviewers: the owner. Leave "Prevent self-review" off: the owner is the only
     reviewer and also pushes the tag.
   - Deployment branches and tags: Selected branches and tags > Add deployment branch or tag rule >
     Ref type Tag, pattern `v*` (plugin repositories) or `nc-lint-v*` (CamCraftLabs). Not
     "Protected branches only" and not a `main` branch rule: the release job runs on the tag's ref,
     so either would refuse every release.
3. **The public plugin repositories get the new workflow with their next release**: `publish.py`
   replaces every file with the reviewed copy. Until then `mkinney/solidcraft-machinability` still
   runs the old workflow, so apply step 1 there first.

**Status (2026-12-12, read from the GitHub API).** Step 1 is applied on all three
repositories: the active tag ruleset `release_tags` — pattern `refs/tags/nc-lint-v*`
on CamCraftLabs and `refs/tags/v*` on the two plugin repositories, bypass for
repository admins (always), rules creation, update and deletion (with
non-fast-forward); the two plugin repositories also carry `protect_main` (no
deletion, no force-push on the default branch)
(https://github.com/mkinney/CamCraftLabs/issues/376#issuecomment-7632101524).
Step 2 is half applied: both plugin repositories have the `release` environment
with the owner as required reviewer (self-review off) and the deployment tag rule
`v*`; `mkinney/CamCraftLabs` has no `release` environment yet. CamCraftLabs holds
no `nc-lint-v*` tag, so nothing is blocked today, but the environment must exist
before the first such tag — the first tag run would create it with no protection.
The note listing the exact settings is on the issue
(https://github.com/mkinney/CamCraftLabs/issues/376#issuecomment-7648980014).

**The live machinability workflow (2026-12-12).** The public
`mkinney/solidcraft-machinability` still runs the pre-#376 workflow: its v0.2.0 to
v0.2.2 releases were pushed by hand rather than by `publish.py`, so the refresh
that replaces every file with the reviewed copy never ran — `release.yml` has not
changed since the repository was created. **Decided:** propose the reviewed file
as a pull request for the owner to review
(https://github.com/mkinney/solidcraft-machinability/pull/2), rather than wait for
the next version or push by hand; the next `publish.py` release would bring the
identical file, and a job cannot merge the PR. `mkinney/solidcraft-moldability`
has had the guarded workflow since its v0.1.0 release, published by `publish.py`.
Until the PR merges or the next release runs, the applied `release_tags` ruleset
covers the gap: only the owner can create a tag there.

**Cost to change.** The guard and the source check are a few shell and Python lines in each
workflow; a different branch name is one string in each, kept identical by the test. Removing the
`release` environment from a job fails `release-guard`.
