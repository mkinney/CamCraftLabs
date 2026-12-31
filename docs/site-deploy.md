# Deploy the evaluation site from GitHub Actions (CamCraftLabs#89, CamCraftLabs#338)

The Labs site ([evaluation-site.md](evaluation-site.md)) lives on **Cloudflare Pages** at **https://labs.craftydevs.org/** (CamCraftLabs#338, [decision](decisions/338-labs-pages.md)). The `pages` job of `.github/workflows/labs-site.yml` deploys it (CamCraftLabs#860 folded it from `ci.yml`): a push to `main` that changes the site publishes it. A pull request is built and tested but never deployed (CamCraftLabs#759, [decision](decisions/759-pages-token.md)). The old host, the DreamHost folder `craftydevs.org/camcraft/labs/` (`labs-site.yml`, below), keeps the site until the owner turns the redirect on. Then each old address answers 301 with the same path on the new name.

## Cloudflare Pages (CamCraftLabs#338)

| When | What |
|---|---|
| Push to `main`, or the CI workflow run by hand on `main` (Actions, `CI`, "Run workflow") | The build of the CI `site` job goes to the Pages project `camcraftlabs` as its production deployment: `https://<project domain>/`, and `https://labs.craftydevs.org/` once the custom domain is added |
| Pull request, from any branch | Nothing is deployed, and the run gets no Cloudflare secret. The preview is build-only: the run's artifact `labs-pages` is the staged site, and `labs-home-screenshot` is a picture of the home page. To look at it: `gh run download <run id> -n labs-pages -D labs-pages`, then `python3 -m http.server -d labs-pages` |

**Order of deploys (CamCraftLabs#540).** The `pages` runs go one at a time, and `queue: max` keeps each waiting run. Before it deploys, a run asks GitHub for the head of `main`. Only the run of that commit deploys. An older one ends green with the notice `not deployed` and does nothing else. So a re-run of an older run does not put the old site back: to go back, revert on `main`, or roll back the deployment in the Cloudflare dashboard. If the deploy run of the newest commit fails, the site keeps the build it has until a newer run succeeds. A skipped run still shows as a deployment of the environment, with no URL, so the environment page can name an older commit than the one that is live. To find the live commit, use the site or the summary of the job that deployed; the summary of a skipped job says "Not deployed".

The `site` job builds the site with the runner's paths remapped away and searches the output for them (as `labs-site.yml` does), then `scripts/site/pages.py stage` copies it to `target/pages`. The copy leaves out the DreamHost `.htaccess` and adds `_headers` (`scripts/site/pages_headers`) and a plain `404.html`, because without a `404.html` Pages answers a missing file with the index page. It refuses a link without its content version, a file over 25 MiB and more than 20,000 files (the limits of Pages). The `pages` job holds the secrets. Before the fold it downloaded the folder the `site` job of `ci.yml` staged; since CamCraftLabs#860 it runs that same build itself (the same `scripts/site/build.sh` with the same remapped paths, then `pages.py stage`) and makes the Pages project if it does not exist yet (`wrangler pages project create camcraftlabs --production-branch main`, as the owner asked on the issue). Then it deploys with `wrangler pages deploy` (Wrangler, Cloudflare's CLI, at a fixed version from npm) and checks the result:

1. **Live page before the deploy**: a headless Chrome profile opens the address and keeps its cache, like a visitor (never fails).
2. **Wait** until the address serves this build's commit on `status/` (at most 5 minutes).
3. **Smoke test** (`scripts/site/smoke.py --follow --settle 300`): every page and file, HTTP 200, the content type, the built bytes of each page, CSS, JS and `.wasm` file, pages with `no-cache`. `--follow` because Pages sends `x.html` on to `x`. `--settle 300` because for some seconds after a deploy Pages can serve the new index and still the older build at another path (the runs of `b7fc99de`, `76c8f6f3` and `aa6c329d` on `main` failed on that). The test then asks for every file again until one whole pass is this build, at most 5 minutes; after that, the bad answers of the last pass fail the run.
4. **Cache headers** (`scripts/site/pages_check.py --settle 300`): each page `no-cache`; each CSS, JS and wasm file, asked for with its `?v=` version, `max-age=31536000, immutable`, and wasm as `application/wasm`; each file of nc2sc and pdf2sc, at the address that the page names, `no-cache` and the very file of the tool's release (CamCraftLabs#1530); `_headers` itself is not served; a missing file answers 404. An address with a bad answer is asked again for at most 5 minutes after the pass, because Pages can still answer a single path from the older build (CamCraftLabs#1197); one that stays bad fails the run.
5. **Live page after the deploy** (`live-test.mjs after`, the same profile, a normal load): the build commit at the end of the page is this build, the WebAssembly checker loads, a test part is checked and "Apply fix" rounds its corners (`live-use.mjs`), the wheel zooms the 3D view without scrolling the page and Full screen enters and leaves (CamCraftLabs#382), and Light and Dark switch the colours. The profile held the build before, so this also shows that a deploy is picked up without a hard reload.
6. **The custom domain**: when `labs.craftydevs.org` is a domain of the project and answers, steps 3 to 5 run there too; until then the job leaves a notice.

Caching on Pages: `_headers` sends `Cache-Control: no-cache` for every answer, then removes it again (`! Cache-Control`) for `.css`, `.js`, `.mjs` and `.wasm`, which get a year with `immutable`. Every link to them carries the file's content hash (`versions.py`, CamCraftLabs#329), so a changed file has a new address. Rules apply in file order, and a header set twice would be joined with a comma (Cloudflare Pages documentation, "Headers"), so the broad rule comes first. The files of nc2sc and pdf2sc are the exception: `no-cache`, see "Pages of other repositories".

Secrets: `CLOUDFLARE_API_TOKEN` (an account API token, Pages: Edit only; renewal in CamCraftLabs#339) and `CLOUDFLARE_ACCOUNT_ID` are secrets of the environment `labs-pages`, which only `main` may use (CamCraftLabs#759). They must not exist as repository secrets too: any branch of this repository could read those. `scripts/workflows/pr_secrets.py` fails CI when a job that a pull request can start names one of them. Only the two wrangler steps get them, through `env`, and those steps run Wrangler and no script of the checkout: `scripts/site/pages.py` reads Wrangler's project list and output file in the steps after them, which have no token (a test checks this). The two steps run in the runner's temp folder, not in the checkout, so npm and Wrangler read no `.npmrc`, `node_modules` or `wrangler.toml` of the branch (`test_pages_token.py`). If Wrangler's project list is not a JSON list, or an entry has no `"Project Name"`, the first step stops with that message and the start of Wrangler's output, instead of trying `project create`. No step prints the secrets, and the run steps never write `${{ }}` (a test checks this). The job has `contents: read` only, and every action in it is pinned by commit SHA.

### Pages of other repositories (CamCraftLabs#1425)

`nc2sc/` and `pdf2sc/` are built in mkinney/nc2sc and mkinney/pdf2sc and served here ([decision](decisions/1425-tool-pages.md)). There is nothing to set up, and no secret.

1. A push to `main` there puts the tested page on that repository's release `page`, signed by GitHub.
2. `.github/workflows/tool-pages.yml` looks at minute 7, 22, 37 and 52. If a page is newer than the live one, it starts `labs-site.yml` on `main`. To look at once: `gh workflow run tool-pages.yml -R mkinney/CamCraftLabs`.
3. Every build of the site takes the newest good page of each tool in (`scripts/site/tool_pages.py`). `https://labs.craftydevs.org/nc2sc/labs-source.json` names the commit that is live.
4. `pages.py stage` puts the files of the page in a folder named by the first 12 digits of that commit, for example `pdf2sc/9e7a8885670a/app.js` (`scripts/site/tool_versions.py`, [decision](decisions/1530-tool-page-versions.md)). While a deploy spreads, a visitor can meet a page that does not start, but never a new page with an old script, and nothing wrong is kept: opening the page again mends it.

- **The log says "is not taken, the one before it is tried".** The newest page file is bad; the line says why. The site shows the page before it. Mend it in the tool's repository; the next push there makes a new file.
- **The build stops with "has no page that can be taken" or "has not published a page yet".** No file is good, or there is none. The site stays as it is. Run `pages.yml` of the tool's repository again for its newest `main` commit.
- **To go back to an older page**, revert in the tool's repository.

### Setup by the repository owner

The project is not made by hand: the first run of the `pages` job makes it, and the run of the pull request that added the job was that first run. Then:

1. **Read the project domain** in the log of a `pages` run, step "The address of this deploy": `project camcraftlabs: <project domain>; ...`. The production runs on `main` report `project camcraftlabs: camcraftlabs.pages.dev` (for example the run of `dbe0649f`, 2026-12-11), so the project domain is **`camcraftlabs.pages.dev`**.
2. **Add the custom domain in Cloudflare first** (Cloudflare Pages documentation, "Custom domains"): Cloudflare dashboard, **Workers & Pages**, the project **camcraftlabs**, **Custom domains**, **Set up a custom domain**, enter `labs.craftydevs.org`, **Continue**. Do this before the DNS record: a CNAME to Pages without the domain added in the dashboard gives error 522.
3. **Add the CNAME record at DreamHost** (the DNS of `craftydevs.org`): type `CNAME`, name `labs` (the host `labs.craftydevs.org`), value `<project domain>` from step 1 (for example `camcraftlabs.pages.dev`). Keep any CAA record of `craftydevs.org` such that it lets Cloudflare's certificate authorities issue a certificate (the same page, "CAA records").
4. **Wait until the dashboard shows the domain as active**, then re-run the CI workflow of the latest `main` commit. Its step "The custom domain labs.craftydevs.org" must run the smoke test, the header check and the live page check on the new name and pass.
5. **Turn the redirect on** (below).

### The redirect from the old address

`scripts/site/htaccess-redirect` holds one Apache 2.4 rule (`RedirectMatch 301`, mod_alias, allowed in `.htaccess` with `AllowOverride FileInfo`). Every address under `/camcraft/labs`, with or without the slash, answers 301 with the same path under `https://labs.craftydevs.org/`. Addresses outside the labs folder do not move. CI runs it in a real Apache (`scripts/site/redirect_apache.py`, Docker image `httpd:2.4`, in the `site` job) on every pull request.

To turn it on, the owner sets the repository variable **`LABS_PAGES_REDIRECT`** to `on` (Settings, Secrets and variables, Actions, Variables, New repository variable). Then the owner runs `labs-site` by hand (Actions, `labs-site`, "Run workflow", branch `main`). From then on, `labs-site.yml` runs the `redirect` job and never the `deploy` job:

1. `redirect_check.py live`: the new name answers 200 for the index, every web tool and the machinability examples. If not, the job stops and nothing is uploaded, so no old address ever points to a name that does not answer.
2. `deploy.sh --rrsync <host>: redirect`: only the labs folder's `.htaccess`, replaced by the redirect (the same key and environment `labs-site` as before; nothing is deleted on the server). When ssh fails (exit code 255 of ssh itself; rsync then ends with 255 or 12), the script tries again after 30 and then 90 seconds, here and in step 4. After the third failure the job is red.
3. `redirect_check.py moved --retry 30`: each old address answers 301 to its new one. A failed pass is checked once more after 30 seconds, and only that second pass counts, so a brief 5xx or network error does not start step 4. When the old host gives no HTTP answer at all (exit code 3), the job is red, but step 4 does not run: a timeout says nothing about the rule, so the redirect stays (CamCraftLabs#1301).
4. Only when step 3 got a wrong HTTP answer after step 2 went up (for example, the host refuses the rule and answers 500), or when the check itself broke: `deploy.sh --rrsync <host>: cache-rules` puts the cache rules (`scripts/site/htaccess`) back as the labs folder's `.htaccess`, and `redirect_check.py restored` checks that each old address answers 200 itself again. The old site's files are still there (nothing is deleted), so the old addresses work as before. The job stays red so the owner sees it; the variable is still `on`, so the next run tries the redirect again.

#### Undo the redirect

To go back for good, delete the variable (or set it to anything but `on`) and run `labs-site` again. The `deploy` job then uploads the site and the cache rules again, and `.htaccess` stops redirecting. Browsers may keep a 301 they have already seen. To put only the cache rules back by hand: `sh scripts/site/deploy.sh <target> cache-rules`, where `<target>` is the labs folder itself: `<alias>:<path>/camcraft/labs` (hand deploy) or `--rrsync <user>@<host>:` (restricted key). As for `redirect`, a tool folder target (`.../camcraft/labs/<tool>`) is refused.

### After the redirect: the heads-up and the links outside this repository

The paths under `camcraft/labs/` were agreed with the CamCraft maintainer on [CamCraftLabs#88](https://github.com/mkinney/CamCraftLabs/issues/88), and CamCraftLabs#338 asks for a heads-up to the maintainer about the move. The owner sends it, on the channel the owner picks, once the `redirect` job has passed. A text to send as it is:

> **Heads-up: the Labs pages moved to https://labs.craftydevs.org/** (CamCraftLabs#338). The pages that we agreed on CamCraftLabs#88 under craftydevs.org/camcraft/labs/ are now served from Cloudflare Pages under their own name. Every old address answers 301 with the same path on the new name (for example `craftydevs.org/camcraft/labs/machinability/` goes to `labs.craftydevs.org/machinability/`), so old links keep working. Nothing else changes: the same pages, built from the same repository, and nothing is uploaded. A merge publishes the site. Why and how: https://github.com/mkinney/CamCraftLabs/blob/main/docs/decisions/338-labs-pages.md

Links that this repository cannot change (each still works through the 301):

- **The published plugin repository:** its README is copied from `release/solidcraft-machinability/repo/README.md`, which links the new address; the next plugin publish carries it over (`release/solidcraft-machinability/make-repo.sh` copies `repo/`).
- **The craftydevs status pages** (`camcraft/status/` on DreamHost) and any other page outside `camcraft/labs/`: the deploy scope of CamCraftLabs#88 lets no job here write there, so the owner edits them by hand.

### Owner's results (CamCraftLabs#338)

The owner fills this in after the steps above; an agent leaves it blank. CamCraftLabs#338 stays open until every row says `pass`. Each row: the date, and `pass`, `fail` or `not done` with a short note (a run link, what was seen).

| # | Check | Date | Result |
|---|---|---|---|
| 1 | Custom domain `labs.craftydevs.org` active in the Cloudflare dashboard | | |
| 2 | DreamHost CNAME `labs` to `camcraftlabs.pages.dev` added | | |
| 3 | CI re-run on the latest `main`: step "The custom domain labs.craftydevs.org" green | | |
| 4 | `LABS_PAGES_REDIRECT=on`, `labs-site` run by hand: `redirect` job green | | |
| 5 | By hand on `https://labs.craftydevs.org/machinability/`: the wasm loads, a check runs, "Apply fix" works, the theme switches | | |
| 6 | After a second merge, the page shows the new build without a hard reload | | |
| 7 | An old address under `/camcraft/labs/` opens the same page on the new name | | |
| 8 | Heads-up sent to the CamCraft maintainer | | |
| 9 | Status pages and the published plugin repository link the new address | | |

## DreamHost (CamCraftLabs#89; until the redirect is on)

The workflow `.github/workflows/labs-site.yml` builds the evaluation site and copies it to `craftydevs.org/camcraft/labs/`. The repository owner does the setup below by hand. The workflow adds no secret, and this repository holds no host name, user name or server path. Reasons: [decision](decisions/89-labs-site-deploy.md).

## What runs

| When | What |
|---|---|
| Push to `main` that changes a tool of the site, the site build, the README or the workflow | Every web tool folder, then the index |
| `workflow_dispatch` with a tool name (for example `nclint-web`) | That tool folder, then the index (`site.css`, `.htaccess`, `index.html`): the tool's pages name `site.css` by its content hash, so it goes up with them (CamCraftLabs#329) |
| `workflow_dispatch` with an empty tool name | The same as a push |
| Pull request | Never. A pull request has no access to the key |

Steps of the job: site tests, build (`scripts/site/build.sh`, with `--remap-path-prefix` so that no runner path is in a page or a `.wasm` file), the output check (`scripts/site/check_site.py`), a search of the output for runner paths, the choice of items (`scripts/site/items.py`), a browser snapshot of the live page before the deploy, the deploy (`scripts/site/deploy.sh --rrsync`, rsync over ssh, never `--delete`), the smoke test (`scripts/site/smoke.py`) and the live page check after the deploy (below).

The smoke test runs `curl` for each deployed page and file at `craftydevs.org/camcraft/labs/...`. It expects HTTP 200 and the right content type (`application/wasm` for `.wasm`, `text/html` for pages, `text/css`, JavaScript). Each page and each `.wasm` must be byte for byte the built file, and each page must come with `Cache-Control: no-cache` (or `no-store`, or a `max-age` of at most 300 s). One wrong answer fails the run. The public address is `SITE_URL` in the workflow. It is public, so it is not a secret.

## Caching (CamCraftLabs#329)

The server keeps CSS, JS and WebAssembly for 30 days under a fixed name. So after a deploy a browser could show the new page with the old style sheet (the theme buttons of the machinability page "did nothing" until a hard reload). Three parts stop that:

- **Versioned links.** `build.sh` runs `scripts/site/versions.py` last. Each link of a page to a `.css`, `.js`, `.mjs` or `.wasm` file gets the file's content hash, `style.css?v=1a2b3c4d5e6f`. So do the relative imports of each script and of each inline `<script>` of a page, and the files of their `fetch(...)` and `new URL(...)`. A browser resolves `fetch("x")` from the page, not from the script, so `versions.py` refuses a relative `fetch` in a script that a page in another folder runs; such a script writes `new URL("x", import.meta.url)`. A script's hash covers the versions of its imports, so a change deep in the imports changes the page's own `app.js?v=...`. A changed file has a new address. An unchanged file keeps its address and its long cache. `versions.py --check` (in `build.sh` and in `deploy.sh`) fails on a link with no version or a stale one.
- **Pages with no-cache.** `scripts/site/htaccess` goes to the labs folder as `.htaccess` with the `index` item. It sends `Cache-Control: no-cache` for `.html` (the browser asks again on each visit; an unchanged page answers 304) and leaves the server's long cache for everything else. It also sets the `application/wasm` type.
- **Files before pages.** The workflow deploys in two passes: first every item without its pages (`SITE_DEPLOY_PART=assets`), then only the pages (`SITE_DEPLOY_PART=pages`). Each pass sends a staged copy that holds only its own files, so no page is on the server before the files it names, and no file goes up next to its pages. A hand deploy of one item does both passes in turn.

Two browser tests check the whole chain:

- **In CI, on every pull request** (`node scripts/site/cache-test.mjs`, the `site` job): a local server sends pages with the `Cache-Control` of `scripts/site/htaccess` and every other file with a 30-day cache. Headless Chrome opens a page, the test "deploys" a new style sheet and script, and then a visit and a normal reload must show the new build. Two controls must show the old build: fixed names (the bug of #329), and versioned links with a page cached for 30 days (on a visit).
- **On the live site, at each deploy** (`crates/machinability-web/web/live-test.mjs`, in `labs-site.yml`): before the deploy, headless Chrome opens the live machinability page and keeps its cache in a profile folder. After the smoke test, the same profile opens the page again with a normal load. The build commit at the end of the page must be this build's, every CSS and JS link must carry `?v=`, and Light and Dark must switch the page colours against the system setting. The snapshot before never fails the run. The check after does.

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

   `<labs dir>` is the server folder that is served as `craftydevs.org/camcraft/labs/`. `rrsync` is the restricted rsync script that comes with rsync (some hosts install it as `rrsync` or `rsync-rrsync`; use the name of your host). The key can write only below that folder. It cannot open a shell and cannot write the site root, `camcraft/status/`, `solidcraft/` or anything else.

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
python3 -I -m unittest discover -s scripts/site -p 'test_pages*.py'        # Pages: stage, _headers, wrangler output, header check, the pages job
python3 -I -m unittest discover -s scripts/site -p 'test_pages_token.py'   # the two token steps: outside the checkout, a bad project list (needs jq)
python3 -I -m unittest discover -s scripts/site -p 'test_smoke_settle.py'  # smoke.py --settle: a deploy still spreading, a build that never arrives
python3 -I -m unittest discover -s scripts/site -p 'test_redirect.py'      # the redirect rule, its check, the LABS_PAGES_REDIRECT switch
python3 -I -m unittest discover -s scripts/site -p 'test_readme_live.py'   # README live links; no file in git links the old address
python3 -I scripts/site/redirect_apache.py                                 # the redirect in a real Apache (needs docker)
python3 -I -m unittest discover -s scripts/site -p 'test_tool_pages.py'    # pages of other repositories: proof, checks, the older page, when a deploy is due
node scripts/site/tool-pages-test.mjs target/pages target/pictures         # nc2sc and pdf2sc of a staged site, used in headless Chrome
node scripts/site/tool-update-test.mjs                                     # a visitor who comes while a tool page is updated
node scripts/site/cache-test.mjs                                           # cache rules in headless Chrome
node --test crates/machinability-web/web/live-test.test.mjs                # verdict of the live page check (theme, check and fix)
```

The workflow tests read the text of `labs-site.yml`. They fail if a `pull_request` trigger, a write permission, an action without a commit SHA, a delete option or an extra secret appears.

## When a run fails

- **Host key error.** `KNOWN_HOSTS` does not match the server. Get the line again and check it.
- **`Connection timed out` in the `redirect` job.** The old host did not answer ssh in three tries, so the `.htaccess` that was there before stays. Run the failed job again when the host answers. ssh ends with 255 for a host key error and for `Permission denied` too, so the log shows those three times in this job: it is one fault, not three.
- **`no answer (timed out)` in the `redirect` job.** The redirect went up, but the web server of the old host did not answer the runner. The redirect stays. Look from another network: `python3 -I scripts/site/redirect_check.py moved <SITE_URL> <LABS_URL> . support/`, with the two addresses of the `redirect` job in `labs-site.yml`. If that passes, the redirect works, and the failed job can run again later.
- **`Permission denied`.** The key or the `authorized_keys` line is wrong, or `DEPLOY_HOST` has the wrong user.
- **rsync error about the destination.** `rrsync` refused a path. Look at its log on the server. The workflow sends only `./` and `<tool>/`.
- **Smoke test fails with HTTP 404 or a wrong content type.** The upload went to a folder that the web server does not serve at `SITE_URL`, or the server does not know `application/wasm`. Add the type on the server (for example `AddType application/wasm .wasm`).
- **Smoke test fails on `Cache-Control` of a page.** The server ignored the labs folder's `.htaccess` (`AllowOverride` without `FileInfo`, or no `mod_headers`). Allow it for the labs folder, or set `Cache-Control: no-cache` for `.html` there another way, then run the workflow again.
- **Live page check fails: "an older page was shown".** A normal load in the browser that had the old build did not get the new page. Check the page's `Cache-Control` (the smoke test line above it) and any cache in front of the server.
- **Live page check fails on the theme.** The page is new but Light or Dark did not change the colours: the style sheet did not load or has no theme colours. Open the page and look at its `style.css?v=...` request.
- **The job does not start.** The branch is not `main`, or the environment `labs-site` does not allow it.
