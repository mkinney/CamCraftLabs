---
issue: 89
summary: "Deploy of the evaluation site from GitHub Actions: rsync over ssh with a new key limited by `rrsync` to the labs folder, a `--rrsync` mode of `deploy.sh` (target only `[user@]host:`, no path), no `DEPLOY_PATH`, environment `labs-site` (main only), pinned actions, `--remap-path-prefix`, smoke test with curl; no hosting service, no `--delete`"
---

## CamCraftLabs#89 - Deploy the evaluation site from GitHub Actions

**Decided.**

- A workflow `labs-site.yml` runs on push to `main` (path filter) and on `workflow_dispatch` with an optional tool name. It never runs on `pull_request`. It uses the GitHub environment `labs-site` (main only) and `permissions: contents: read` (the job adds read access to issues and pull requests for `gh`). Every action is pinned by commit SHA.
- The upload is rsync over ssh with a new deploy key. On the server the key is limited with `rrsync` to the labs folder. The remote side then sees the labs folder as its root, so the destination is a relative path (`./` or `<tool>/`).
- `deploy.sh` gets a second mode, `--rrsync`. Its target is only `[user@]host:`. It refuses a path, `..`, an absolute path and any item that is not `index` or a tool folder name. The first mode (ssh alias and full path, must end in `/camcraft/labs`) stays unchanged for the owner's hand deploy. Neither mode passes a delete option to rsync.
- The secrets are `DEPLOY_KEY`, `KNOWN_HOSTS` and `DEPLOY_HOST` (user@host, a secret). There is no `DEPLOY_PATH`: with `rrsync` the path is fixed on the server. The workflow does not read one.
- A push deploys each web tool folder of `tools.toml`, then the index. A dispatch with a tool name deploys only that folder. `scripts/site/items.py` makes that list and refuses a name that is not a web tool.
- The build sets `--remap-path-prefix` for the workspace, the cargo folder and the rustup folder. A step then searches the output (text and binary) for the runner paths and fails if it finds one.
- The smoke test (`scripts/site/smoke.py`) runs `curl` on the public address for the folder page and each file of each deployed item. It expects HTTP 200 and `application/wasm` for `.wasm` (and the matching type for pages, CSS and JavaScript). The public address is in the workflow. It holds no host name of the server, no user name and no server path.
- Tests: `test_deploy.py` (`RrsyncModeTests`, with a stub `rsync`), `test_labs_deploy.py` (rules of the workflow text, `items.py`, `smoke.py` against a local server).

**Why.**

- The owner asked for a deploy that needs no one at a keyboard and that leaves a record in the Actions log.
- A key limited by `rrsync` makes the subtree rule hold on the server, not only in a script. A bug in the workflow or in `deploy.sh` cannot write outside the labs folder.
- The second mode is needed because the remote root is the labs folder. The old rule (target ends in `/camcraft/labs`) cannot hold when the path is hidden from the client. The new mode narrows the input to the only forms that are safe.
- Secrets and the host name stay outside the repository (owner decision). Making `DEPLOY_HOST` a secret keeps the user name and the host out of the logs, because GitHub masks secrets.
- A manual dispatch for one tool lets the owner re-publish a single page without touching the others.

**Dropped.**

- A hosting service (GitHub Pages, Cloudflare Pages and similar). The site already lives at a domain of the owner, under other folders (`camcraft/status/`, `solidcraft/`) that a Pages deploy would replace or must not touch. A Pages artifact is a whole site, not a subtree. rsync into one folder keeps the other folders untouched.
- A `DEPLOY_PATH` variable or secret. With `rrsync` it has no use, and a wrong value would only fail at the server.
- rsync `--delete`. A page that the build no longer makes stays on the server until the owner removes it. A wrong build can then never empty the folder.
- A deploy from pull requests or on a schedule. A pull request must not reach the key, and nothing needs a timer.
- A full-site deploy on every dispatch. One tool at a time is the rule of `deploy.sh` (CamCraftLabs#88).

**Cost to change.** Another host or key type: change the three secrets and `docs/site-deploy.md`. Another server folder: change only the `authorized_keys` line on the server, and `SITE_URL` in the workflow. A new web tool needs no change here: it joins when its `tools.toml` entry has `web = true`. If the server stops using `rrsync`, `deploy.sh --rrsync` would have to learn a path again, and the subtree rule would again rest on the script only.
