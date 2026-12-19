---
issue: 88
summary: "Evaluation site: static folder with a computed index of the web tools only (status from issues and merged PRs, three groups), nclint-web live page, an output check for links, banner, commit and private data; `deploy.sh` copies one folder into `camcraft/labs` only, never `--delete`, run by the owner, not CI"
---

## CamCraftLabs#88 - Evaluation site: layout and status rules

**Decided.**

- **Layout.** One static folder, `<site>/`. `index.html` is the index. Each tool has a folder `<site>/<id>/` with its page. The live pages are `nclint-web/`, `formulas-web/` and `machinability/` (each a built WebAssembly page, copied, with the evaluation banner and the build commit added) and `support/` (a static page, [88-support-page.md](88-support-page.md)). Only tools that run in the browser have a page and a row. The index keeps the three groups of the hand-made index (check posted G-code, control facts, review and project tools); an empty group is left out. Every page carries "Labs evaluation build - not a released tool" and the build commit, uses one local style sheet, and has a CSP that allows no script and no external request.
- **Where the index comes from.** The tool list and the one-line description come from the README table "Utilities". `scripts/site/tools.toml` maps a row to a folder id, a group, a `web` flag and the issues that track the tool. Only rows with `web = true` are listed. A README row with no entry is not listed and the build warns; it does not fail, so a new README row from another PR cannot break `main`.
- **Status rules**, computed from the tracked issues and the merged pull requests (`gh`, written to a JSON file first so the tests need no network):
  - `works`: every tracked issue is closed as completed, or is open with a "Done means" list in which every item is checked and a merged PR names it.
  - `partial`: at least one merged PR names a tracked issue, but not `works`.
  - `planned`: no merged PR names any tracked issue.
  - `unknown`: no issue data for the tool.
  - A merged PR "names" an issue when its title or body has `Fixes`, `Closes`, `Resolves` or `Refs` followed by `#N` or `<owner>/CamCraftLabs#N`, or has `CamCraftLabs#N`. A reference to another repository (`NeoTech/Camcraft#N`) does not count.
  - "What remains" is the unchecked items under "Done means" of the open issues. When the section has no checklist (all current tool issues), the shortened text of the section is shown and the status stays as computed. An open issue with no such section says so and links to the issue; no list is invented.
- **Build and deploy.** `scripts/site/build.sh [out]` builds the WebAssembly pages, the site and runs the check. The CI job `site` (every pull request and push) runs the tests and the build and uploads the folder as an artifact; it never runs `deploy.sh`. The deploy is the workflow `labs-site.yml`, on `main` only, with a key that the server limits to the labs folder (CamCraftLabs#89, [89-labs-site-deploy.md](89-labs-site-deploy.md)); this replaced "the deploy is run by the repo owner's session" of the first version. The repository holds no host, user or path.
- **The formulas page** (`formulas-web/`) computes only what the user typed into the formulas of `data/formulas/formulas.jsonl`. No input has a default, example or placeholder value, so the page never suggests a cutting speed, a chip load or a depth of cut; the footer says that a formula is not a cutting recommendation. Each calculator shows the record's relation, valid range, source and page, read from the data file built into the module. A result that is not a finite number is refused with a message, never shown. `crates/formulas-web/web/test.mjs` pins the no-default rule.
- **Deploy limits** (repo owner, issue comment of 2026-12-07): `scripts/site/deploy.sh <target> <item>` writes only into the `camcraft/labs/` subtree. It refuses a target that does not end in `/camcraft/labs` or `/camcraft/labs/<tool>` (and a target with `..` or a space), before it reads or writes anything. It never deletes on the target (no rsync delete option). It copies one item at a time: `index` (`index.html` and `site.css`) or one tool folder. The check of the output runs first. `DeployTests` pin the refusals and that sibling folders and stale files stay.
- **The output check** (`scripts/site/check_site.py`, run by CI, by `deploy.sh` and by the unit tests): every link resolves inside the output, external links go to `github.com` only, no script loads from a URL (whatever the host), every page has the banner and the same build commit (`unknown` counts as missing), and no text file has a home path, an e-mail address, a `user@host:` target or a host name other than `github.com` (in a URL or as a bare dotted name; file names such as `example.nc` are not host names; in `.js`, `.mjs` and `.css` files a bare name is a host name only when it ends in a real top-level domain, because `object.member` is code: [88-support-page.md](88-support-page.md)).
- **Implementation.** Python standard library only (3.11 or newer for `tomllib`), as `support/` does. No new dependency.

**Why.** The README says what each tool is, `gh` says what is done, and both change often; computing the index keeps it true. A check on the output is the only way to keep private data off pages that other people read. Static files with no script keep the page safe to host anywhere.

**Dropped.**

- A hand-written index: it goes stale.
- An `xtask` or a Rust site generator: more code for a page list; Python matches the existing `support/` builder.
- Failing the build on an unregistered README row: it would break `main` when another PR adds a row.
- Report pages for command-line tools (`nc-lint`, `nc-sim`, `offset-check`, `ncfacts`; the first version of this PR built them) and a row for every README tool: the owner reduced the scope (issue comment of 2026-12-07, "deploy only tools that run in the browser"). `reports.py` and the `--min-reports` rule are gone. If report pages are wanted later as a build artifact that is never deployed, that needs the owner's answer on CamCraftLabs#88 first.
- `rsync --delete`: one wrong target would delete live pages outside the build. The owner forbade it.
- Deploying the whole site in one call: the owner wants one tool folder or the index at a time.
- A WebAssembly build of `formulas` or `machinability` in the first slice. Both came later as their own slices: `machinability/` with its own STEP reader (CamCraftLabs#97) and `formulas-web/` (CamCraftLabs#168, PR #161; millimetre or inch entry in PR #199).
- Default or example values on the formulas page: a number shown by the page would read as a recommendation, and cutting data must come from the tool maker.
- The README "State" column as the source of "what remains": it is written by hand.

**Cost to change.** Status rules are one file (`status.py`) with tests. A new web tool is its own page folder plus one `tools.toml` entry with `web = true`.
