# Deploy the evaluation site from GitHub Actions (CamCraftLabs#89)

The workflow `.github/workflows/labs-site.yml` builds the evaluation site ([evaluation-site.md](evaluation-site.md)) and copies it to `https://craftydevs.org/camcraft/labs/`. The repository owner does the setup below by hand. The workflow adds no secret, and this repository holds no host name, user name or server path. Reasons: [decision](decisions/89-labs-site-deploy.md).

## What runs

| When | What |
|---|---|
| Push to `main` that changes a tool of the site, the site build, the README or the workflow | Every web tool folder, then the index |
| `workflow_dispatch` with a tool name (for example `nclint-web`) | Only that tool folder. The index stays as it is |
| `workflow_dispatch` with an empty tool name | The same as a push |
| Pull request | Never. A pull request has no access to the key |

Steps of the job: site tests, build (`scripts/site/build.sh`, with `--remap-path-prefix` so that no runner path is in a page or a `.wasm` file), the output check (`scripts/site/check_site.py`), a search of the output for runner paths, the choice of items (`scripts/site/items.py`), the deploy (`scripts/site/deploy.sh --rrsync`, rsync over ssh, never `--delete`) and the smoke test (`scripts/site/smoke.py`).

The smoke test runs `curl` for each deployed page and file at `https://craftydevs.org/camcraft/labs/...`. It expects HTTP 200 and the right content type (`application/wasm` for `.wasm`, `text/html` for pages, `text/css`, JavaScript). One wrong answer fails the run. The public address is `SITE_URL` in the workflow. It is public, so it is not a secret.

The workflow has `permissions: contents: read`. The job adds `issues: read` and `pull-requests: read` for the read-only `gh` calls of the build (the job token, no other token). Every action is pinned by commit SHA.

## Setup by the repository owner

Do these steps on your own machine and on the server. Use your real names there. Never write them in this repository, an issue or a pull request.

1. **Make a new key** that you use only for this deploy:

   ```sh
   ssh-keygen -t ed25519 -N '' -C 'labs-site deploy' -f labs-site-key
   ```

   Keep `labs-site-key` (private) for step 4. Delete both files from your machine after step 4.

2. **Limit the key on the server.** Add one line to `authorized_keys` of the deploy user. It holds the public key (`labs-site-key.pub`) and the restrictions:

   ```text
   command="rrsync <labs dir>",no-pty,no-port-forwarding,no-agent-forwarding,no-X11-forwarding ssh-ed25519 AAAA... labs-site deploy
   ```

   `<labs dir>` is the server folder that is served as `https://craftydevs.org/camcraft/labs/`. `rrsync` is the restricted rsync script that comes with rsync (some hosts install it as `rrsync` or `rsync-rrsync`; use the name of your host). The key can write only below that folder. It cannot open a shell and cannot write the site root, `camcraft/status/`, `solidcraft/` or anything else.

3. **Make the GitHub environment** `labs-site` (Settings, Environments). Under "Deployment branches and tags", select "Selected branches and tags" and add the branch `main` only.

4. **Add three secrets to the environment** (not to the repository):

   | Secret | Value |
   |---|---|
   | `DEPLOY_KEY` | the private key, the whole file `labs-site-key`, with its first and last line |
   | `KNOWN_HOSTS` | the `known_hosts` line of the server: `ssh-keyscan -t ed25519 <host>`, checked against the host key that you know |
   | `DEPLOY_HOST` | `<user>@<host>` of the deploy user (a secret, so it does not show in logs) |

   There is no `DEPLOY_PATH`. See the next section.

5. **Try it.** Run the workflow by hand (Actions, `labs-site`, "Run workflow", branch `main`) with the tool name `nclint-web`. The run must end green, and the smoke test lists each URL with `ok`.

## Why there is no path

With the `rrsync` key the remote side sees the labs folder as its root. So the rsync destination is `<user>@<host>:` with a relative path: `./` for `index.html` and `site.css`, and `<tool>/` for a tool folder. It is not an absolute server path. `deploy.sh --rrsync` accepts only that form.

`deploy.sh` has two modes:

| Mode | Command | Target rule |
|---|---|---|
| Hand deploy by the owner (ssh alias and full path) | `scripts/site/deploy.sh <alias>:<path>/camcraft/labs <item>` | The target must end in `/camcraft/labs` or `/camcraft/labs/<tool>`, with no `..` |
| Restricted key (CI) | `scripts/site/deploy.sh --rrsync <user>@<host>: <item>` | The target is only `[user@]host:`. A path, `..`, an absolute path and a bad item name are refused. The item is `index` or a tool folder name (`a-z`, `0-9`, `-`) |

Both modes check the site with `check_site.py` before the upload, and neither passes a delete option to rsync. A file that the build no longer makes stays on the server until you remove it.

A `DEPLOY_PATH` variable is not needed in `--rrsync` mode, and the workflow does not read one. Use the path form only for your own hand deploy.

## Tests

```sh
python3 -I -m unittest discover -s scripts/site -p 'test_deploy.py'        # both deploy.sh modes, a stub rsync
python3 -I -m unittest discover -s scripts/site -p 'test_labs_deploy.py'   # workflow rules, items, smoke test
```

The workflow tests read the text of `labs-site.yml`. They fail if a `pull_request` trigger, a write permission, an action without a commit SHA, a delete option or an extra secret appears.

## When a run fails

- **Host key error.** `KNOWN_HOSTS` does not match the server. Get the line again and check it.
- **`Permission denied`.** The key or the `authorized_keys` line is wrong, or `DEPLOY_HOST` has the wrong user.
- **rsync error about the destination.** `rrsync` refused a path. Look at its log on the server. The workflow sends only `./` and `<tool>/`.
- **Smoke test fails with HTTP 404 or a wrong content type.** The upload went to a folder that the web server does not serve at `SITE_URL`, or the server does not know `application/wasm`. Add the type on the server (for example `AddType application/wasm .wasm`).
- **The job does not start.** The branch is not `main`, or the environment `labs-site` does not allow it.
