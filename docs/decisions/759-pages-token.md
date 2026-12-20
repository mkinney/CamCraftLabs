---
issue: 759
summary: "The Cloudflare Pages secrets are read only by the production deploy: a push to main or a run by hand on main, in the environment `labs-pages`, which only `main` may use; pull requests get a build-only preview (the `labs-pages` artifact) and no Pages deploy; `scripts/workflows/pr_secrets.py` fails CI when another job names a Cloudflare secret"
---

## CamCraftLabs#759 - No pull request job can read the Cloudflare Pages token

**Decided.**

- **Production only.** The `pages` job of `ci.yml` runs on a push to `main` and on `workflow_dispatch` on `main`, nothing else. It always runs in the environment `labs-pages`, so it can read the secrets from there. It keeps `contents: read`.
- **No preview deploy.** A pull request gets a build-only preview. The `site` job already builds, tests and stages the site without a secret and uploads it as the artifact `labs-pages`, with a screenshot of the home page as `labs-home-screenshot`. To see a change, download the artifact and serve the folder.
- **A check.** `scripts/workflows/pr_secrets.py` runs in the CI job `workflow-pins`. A job may name `CLOUDFLARE_*` only with the exact `if:` above and `environment: labs-pages`. It also refuses the secrets in a workflow-level `env:` or a local action, `secrets` used as a whole (`toJSON(secrets)`, `secrets: inherit`) and `pull_request_target`.

This replaces the parts of [338-labs-pages.md](338-labs-pages.md) about previews per pull request and repository secrets, and the pull request case of [540-pages-order.md](540-pages-order.md). The move of the token to the environment is recorded in [the issue](https://github.com/mkinney/CamCraftLabs/issues/759#issuecomment-7872577430).

**Why.** GitHub runs the workflow file of the pull request's own branch. With repository secrets, anyone who can push a branch could read a token that can replace the production site, before any review. An `if:` in the file does not stop that, because the branch can change it. The branch rule of the environment does, because it is a setting of the repository and not a file. The check in CI is for mistakes: a hostile branch can change the check too.

**Limits.** The protection is complete only when the repository secrets of the same names are deleted. Until then a branch can still read them. The live checks (wait, smoke test, cache headers, live page) now run only after a merge, so a fault that only Cloudflare shows is seen on production. The `site` job still runs the browser tests and the stage checks on every pull request.

**Dropped.**

- A second token for previews in `labs-pages-preview`: the issue says that Pages: Edit may not be limitable to one project, so a preview token could still replace production.
- A separate Cloudflare account for previews: a new account and token to keep, for a preview that the artifact already gives.
- Previews from `workflow_run` or `pull_request_target`: both run with the secrets of `main` on content of a branch.
- The deploy job in a workflow file of its own: it needs the artifact of the `site` job, so it would build the site a second time or use `workflow_run`.

**Cost to change.** Previews again: a token that cannot touch production, in its own environment, a job for it, and a second allowed pair of `if:` and environment in `pr_secrets.py`.
