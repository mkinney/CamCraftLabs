# Evaluation site (CamCraftLabs#88)

A static site, built from this repository, so that the maintainers can try each Labs tool that runs in the browser without building it. Command-line tools have no page (owner decision, 2026-12-07). Layout and status rules: [decision](decisions/88-evaluation-site.md).

## Build

You need Rust with the target `wasm32-unknown-unknown`, Python 3.11 or newer, and the GitHub CLI `gh` logged in (it reads the issues and merged pull requests of this repository).

```sh
scripts/site/build.sh target/site       # builds, then checks the output
python3 -I -m unittest discover -s scripts/site -p 'test_*.py'
```

Without `gh`, run `python3 -I scripts/site/fetch_gh.py issues.json` where you have it, and set `SITE_GH_JSON=issues.json`.

## Deploy

The site lives on Cloudflare Pages at https://labs.craftydevs.org/ (CamCraftLabs#338). The `pages` job of `ci.yml` publishes each push to `main`; a pull request is built and tested, not deployed ([site-deploy.md](site-deploy.md)). Until the owner turns on the redirect from the old address, the workflow `labs-site.yml` also copies the site from `main` to the DreamHost folder `craftydevs.org/camcraft/labs/` (CamCraftLabs#89). The repository owner can also deploy there by hand, one part at a time:

```sh
scripts/site/deploy.sh <host>:<path>/camcraft/labs index        # index.html and site.css
scripts/site/deploy.sh <host>:<path>/camcraft/labs nclint-web   # one tool folder
scripts/site/deploy.sh <host>:<path>/camcraft/labs/nclint-web nclint-web   # same, target names the tool
```

The item `redirect` sends only the labs folder's `.htaccess`, as the 301 to labs.craftydevs.org (`scripts/site/htaccess-redirect`). With the restricted CI key the target is only `<user>@<host>:` and the flag `--rrsync` goes first (see [site-deploy.md](site-deploy.md)). `SITE_DRY_RUN=1` lists only. The script refuses any target that does not end in `/camcraft/labs` or `/camcraft/labs/<tool>` (and any target with `..`). It never deletes on the server. Nothing outside `camcraft/labs` is written. Tests: `scripts/site/test_deploy.py`.

## Pages

| Page | Kind | Source |
|---|---|---|
| index | the home page for visitors (CamCraftLabs#997): groups (check G-code, G-code to a model, check a part, SolidCraft plugins, formulas, docs in your language, support), each tool with a plain name, one line and a link; a plugin links its repository with the tag of its latest release (read by `fetch_gh.py` at build time); the docs line names the languages that have translated pages; one short evaluation line, and the short build commit at the bottom. `home.py --check` fails the build when a web tool, a plugin or a docs language is missing from it | `scripts/site/home.d/*.toml` (one file per entry), `release/solidcraft-*/repo/README.md`, `gh` |
| `status/` | computed tables of the web tools: Tool, What it does, Status (works / pilot / planned, computed; or the word that a person sets as `state` in the registry: pilot, prototype, alpha); when work remains, one link to a GitHub search for the tool's open issues; the issue and PR numbers and the open "Done means" items in one collapsed "Evidence" block per tool; how status is computed in the footer (CamCraftLabs#457; moved off the home page by CamCraftLabs#997) | README, `gh`, `scripts/site/tools.toml` |
| `nclint-web/` | live: nc-lint as WebAssembly | `crates/nclint-web` |
| `postcheck-web/` | live: the post checker as WebAssembly, with optional machine limits | `crates/postcheck-web`, `crates/camcraft-postcheck` |
| `formulas-web/` | live: the published formulas as a calculator (WebAssembly), each with relation, valid range, source and page; millimetre or inch entry; no input has a default value | `crates/formulas-web`, `data/formulas/`, `data/refs/` |
| `machinability/` | live: STEP reader and machinability as WebAssembly, 3D view | `crates/machinability-web` |
| `moldability/` | live: the mold checks (injection molding, gravity casting) of a STEP or STL file or a SolidCraft design (with the reader in `machinability/design-reader/`) as WebAssembly, 3D view; `examples/`: a report for each case of `data/mold/expected.json` | `crates/moldability-web`, `scripts/site/moldability_examples.py` |
| `plugins/` | static: the SolidCraft plugins (CamCraftLabs#1258), each with a strip of three pictures, what it does, who it is for, how to install it and its links. Version, date, permissions and the oldest SolidCraft version come from the plugin's latest release when the site is built (`fetch_gh.py`); what cannot be read is left out. A new release shows with the next build of the site | `scripts/site/plugins.d/*.toml` (one file per plugin), `scripts/site/strips/` (the pictures; its README says where they come from), `release/solidcraft-*/repo/`, `gh` |
| `support/` | static: support tiers, status and help asks of each CamCraft post, with filters (`filter.js`) | `support/build_page.py --site`, `data/support/` ([decision](decisions/88-support-page.md)) |

Publishing is OK'd for every Labs evaluation page under `camcraft/labs/` ([decision](decisions/88-publishing-ok.md)), now served at labs.craftydevs.org ([decision](decisions/338-labs-pages.md)). Deploy the `support` folder before an index that links it. The `status/`, `docs/` and `plugins/` folders go up with the whole site in the Pages job; the item-by-item copy of `deploy.sh` does not carry them. The page `machinability/` shows pictures from `plugins/strips/`, so it needs the `plugins/` folder beside it.

A further tool joins the site when it has a browser build: its page folder, one `--live` line in `build.sh` and a `tools.toml` entry with `web = true`, and a `scripts/site/home.d/<tool>.toml` file with its plain name and line for the home page (a test checks that `build.sh` builds a page for every web tool). Both candidates that CamCraftLabs#88 named (`formulas`, `machinability`) have their page now.

CI's `site` job also takes a full-page picture of the built index in headless Chrome (`node scripts/site/screenshot.mjs target/site labs-home.png`) and uploads it as the artifact `labs-home-screenshot`, so a review of a change to the index sees it without a build. The index as of CamCraftLabs#457: [labs-home.png](images/labs-home.png).

Build one page alone: `sh crates/formulas-web/build.sh` (then `node crates/formulas-web/web/test.mjs target/formulas-web`), and the same for `nclint-web`, `postcheck-web`, `machinability-web` and `moldability-web` (the last two tests also take the path of the command-line tool).

Each page says in one short line at its top what is true for it (CamCraftLabs#1614). The lines are in one place, `LINES` in `scripts/site/sitelib.py`, by folder:

| Page | What it says |
|---|---|
| index | free tools that still grow; results can be wrong, so check them |
| `machinability/`, `moldability/` | the plugin is released (with a link to its latest release); this page runs the newest code, which can be ahead of the release; results can be wrong, so check them |
| `machinability/examples/`, `moldability/examples/` | made with the newest code, which can be ahead of the released plugin; results can be wrong, so check them |
| `nclint-web/`, `postcheck-web/`, `formulas-web/` | an early version; results can be wrong, so check them |
| `support/` | no line: its title says prototype, and its own notice says that a tier is not a safety certificate |
| `plugins/`, `status/` | no line: they are no tools |
| `docs/` with the glossary | no line: their own notices say that the texts are unofficial and what nobody has reviewed |

A line has no version number, because it would get old. A new page needs an entry there. Each page ends with the build commit in small type: 8 letters that link the whole commit. The pages of nc2sc and pdf2sc have the notice of their own repositories.

`scripts/site/check_site.py` fails the build when a link breaks, a page lacks its line or the commit, has a line that is not its own or still says "not a released tool" or "evaluation build", a script loads from outside, or a text file holds a home path, an e-mail address, a `user@host:` target or a host name other than `github.com`. A bare dotted name is a host name in prose unless it ends in a file extension (`.nc`, ...) or is exactly the name of a CamCraft post or machine file listed in `data/support/` (any other `x.cps` or `x.mch` is a host), or the one SolidCraft command that the mold reports print (`solid.draft`). A whole page is checked this way, inline `<script>` and `<style>` included. Only in `.js`, `.mjs` and `.css` files is a bare name a host when it ends in a real top-level domain, because `object.member` is code there. The translated docs previews under `docs/` (CamCraftLabs#768) have their own lists of hosts and no bare-name rule, and `scripts/site/docs_check.py` checks them: [docs-previews.md](docs-previews.md).
