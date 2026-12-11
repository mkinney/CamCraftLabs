# Deploy the evaluation site from GitHub Actions (CamCraftLabs#89)

The workflow `.github/workflows/labs-site.yml` builds the evaluation site ([evaluation-site.md](evaluation-site.md)) and copies it to `https://craftydevs.org/camcraft/labs/`. The repository owner does the setup below by hand. The workflow adds no secret, and this repository holds no host name, user name or server path. Reasons: [decision](decisions/89-labs-site-deploy.md).

## What runs

| When | What |
|---|---|
| Push to `main` that changes a tool of the site, the site build, the README or the workflow | Every web tool folder, then the index |
| `workflow_dispatch` with a tool name (for example `nclint-web`) | That tool folder, then the index (`site.css`, `.htaccess`, `index.html`): the tool's pages name `site.css` by its content hash, so it goes up with them (CamCraftLabs#329) |
| `workflow_dispatch` with an empty tool name | The same as a push |
| Pull request | Never. A pull request has no access to the key |

Steps of the job: site tests, build (`scripts/site/build.sh`, with `--remap-path-prefix` so that no runner path is in a page or a `.wasm` file), the output check (`scripts/site/check_site.py`), a search of the output for runner paths, the choice of items (`scripts/site/items.py`), a browser snapshot of the live page before the deploy, the deploy (`scripts/site/deploy.sh --rrsync`, rsync over ssh, never `--delete`), the smoke test (`scripts/site/smoke.py`) and the live page check after the deploy (below).

The smoke test runs `curl` for each deployed page and file at `https://craftydevs.org/camcraft/labs/...`. It expects HTTP 200 and the right content type (`application/wasm` for `.wasm`, `text/html` for pages, `text/css`, JavaScript). Each page and each `.wasm` must be byte for byte the built file, and each page must come with `Cache-Control: no-cache` (or `no-store`, or a `max-age` of at most 300 s). One wrong answer fails the run. The public address is `SITE_URL` in the workflow. It is public, so it is not a secret.

## Caching (CamCraftLabs#329)

The server keeps CSS, JS and WebAssembly for 30 days under a fixed name. So after a deploy a browser could show the new page with the old style sheet (the theme buttons of the machinability page "did nothing" until a hard reload). Three parts stop that:

- **Versioned links.** `build.sh` runs `scripts/site/versions.py` last. Each link of a page to a `.css`, `.js`, `.mjs` or `.wasm` file gets the file's content hash, `style.css?v=1a2b3c4d5e6f`. So do the relative imports of each script and of each inline `<script>` of a page, and the files of their `fetch(...)` and `new URL(...)`. A browser resolves `fetch("x")` from the page, not from the script, so `versions.py` refuses a relative `fetch` in a script that a page in another folder runs; such a script writes `new URL("x", import.meta.url)`. A script's hash covers the versions of its imports, so a change deep in the imports changes the page's own `app.js?v=...`. A changed file has a new address. An unchanged file keeps its address and its long cache. `versions.py --check` (in `build.sh` and in `deploy.sh`) fails on a link with no version or a stale one.
- **Pages with no-cache.** `scripts/site/htaccess` goes to the labs folder as `.htaccess` with the `index` item. It sends `Cache-Control: no-cache` for `.html` (the browser asks again on each visit; an unchanged page answers 304) and leaves the server's long cache for everything else. It also sets the `application/wasm` type.
- **Files before pages.** The workflow deploys in two passes: first every item without its pages (`SITE_DEPLOY_PART=assets`), then only the pages (`SITE_DEPLOY_PART=pages`). Each pass sends a staged copy that holds only its own files, so no page is on the server before the files it names, and no file goes up next to its pages. A hand deploy of one item does both passes in turn.

Two browser tests check the whole chain:

- **In CI, on every pull request** (`node scripts/site/cache-test.mjs`, the `site` job): a local server sends pages with the `Cache-Control` of `scripts/site/htaccess` and every other file with a 30-day cache. Headless Chrome opens a page, the test "deploys" a new style sheet and script, and then a visit and a normal reload must show the new build. Two controls must show the old build: fixed names (the bug of #329), and versioned links with a page cached for 30 days (on a visit).
- **On the live site, at each deploy** (`crates/machinability-web/web/live-test.mjs`, in `labs-site.yml`): before the deploy, headless Chrome opens the live machinability page and keeps its cache in a profile folder. After the smoke test, the same profile opens the page again with a normal load. The banner must show this build's commit, every CSS and JS link must carry `?v=`, and Light and Dark must switch the page colours against the system setting. The snapshot before never fails the run. The check after does.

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

With the `rrsync` key the remote side sees the labs folder as its root. So the rsync destination is `<user>@<host>:` with a relative path: `./` for `index.html`, `site.css` and `.htaccess`, and `<tool>/` for a tool folder. It is not an absolute server path. `deploy.sh --rrsync` accepts only that form.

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
node scripts/site/cache-test.mjs                                           # cache rules in headless Chrome
node --test crates/machinability-web/web/live-test.test.mjs                # verdict of the live page check
```

The workflow tests read the text of `labs-site.yml`. They fail if a `pull_request` trigger, a write permission, an action without a commit SHA, a delete option or an extra secret appears.

## When a run fails

- **Host key error.** `KNOWN_HOSTS` does not match the server. Get the line again and check it.
- **`Permission denied`.** The key or the `authorized_keys` line is wrong, or `DEPLOY_HOST` has the wrong user.
- **rsync error about the destination.** `rrsync` refused a path. Look at its log on the server. The workflow sends only `./` and `<tool>/`.
- **Smoke test fails with HTTP 404 or a wrong content type.** The upload went to a folder that the web server does not serve at `SITE_URL`, or the server does not know `application/wasm`. Add the type on the server (for example `AddType application/wasm .wasm`).
- **Smoke test fails on `Cache-Control` of a page.** The server ignored the labs folder's `.htaccess` (`AllowOverride` without `FileInfo`, or no `mod_headers`). Allow it for the labs folder, or set `Cache-Control: no-cache` for `.html` there another way, then run the workflow again.
- **Live page check fails: "an older page was shown".** A normal load in the browser that had the old build did not get the new page. Check the page's `Cache-Control` (the smoke test line above it) and any cache in front of the server.
- **Live page check fails on the theme.** The page is new but Light or Dark did not change the colours: the style sheet did not load or has no theme colours. Open the page and look at its `style.css?v=...` request.
- **The job does not start.** The branch is not `main`, or the environment `labs-site` does not allow it.
