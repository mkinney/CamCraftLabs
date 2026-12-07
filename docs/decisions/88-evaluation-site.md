## CamCraftLabs#88 - Evaluation site: layout and status rules

**Decided.**

- **Layout.** One static folder, `<site>/`. `index.html` is the index. Each tool has a folder `<site>/<id>/` with its page. `nclint-web/` is the live page (the built WebAssembly page, copied, with the evaluation banner and the build commit added). The report pages are `nc-lint/`, `nc-sim/`, `offset-check/` and `ncfacts/`: the tool runs at build time on example inputs of this repository, and the page shows the exact command, the exit code and the output. Every page carries "Labs evaluation build - not a released tool" and the build commit, uses one local style sheet, and has a CSP that allows no script and no external request.
- **Where the index comes from.** The tool list and the one-line description come from the README table "Utilities". `scripts/site/tools.toml` only maps a row to a folder id and to the issues that track the tool. A README row with no entry shows as `unknown` and the build warns; it does not fail, so a new README row from another PR cannot break `main`.
- **Status rules**, computed from the tracked issues and the merged pull requests (`gh`, written to a JSON file first so the tests need no network):
  - `works`: every tracked issue is closed as completed, or is open with a "Done means" list in which every item is checked and a merged PR names it.
  - `partial`: at least one merged PR names a tracked issue, but not `works`.
  - `planned`: no merged PR names any tracked issue.
  - `unknown`: no issue data for the tool.
  - A merged PR "names" an issue when its title or body has `Fixes`, `Closes`, `Resolves`, `Refs` or `CamCraftLabs` followed by `#N`.
  - "What remains" is the unchecked items under "Done means" of the open issues. An open issue with no such list says so and links to the issue; no list is invented.
- **Build and deploy.** `scripts/site/build.sh [out]` builds the binaries, the WebAssembly page, the site and runs the check. `scripts/site/deploy.sh <target>` checks the site and copies it with `rsync` to the target (argument or `SITE_DEPLOY_TARGET`). The repository holds no host, user or path. CI runs the tests and the build and uploads the folder as an artifact; it never runs `deploy.sh`.
- **The output check** (`scripts/site/check_site.py`, run by CI, by `deploy.sh` and by the unit tests): every link resolves inside the output, external links go to `github.com` only, every page has the banner and the same build commit, and no text file has a home path, an e-mail address or a host name other than `github.com`.
- **Implementation.** Python standard library only (3.11 or newer for `tomllib`), as `support/` does. No new dependency.

**Why.** The README says what each tool is, `gh` says what is done, and both change often; computing the index keeps it true. A check on the output is the only way to keep private data off pages that other people read. Static files with no script keep the page safe to host anywhere.

**Dropped.**

- A hand-written index: it goes stale.
- An `xtask` or a Rust site generator: more code for a page list; Python matches the existing `support/` builder.
- Failing the build on an unregistered README row: it would break `main` when another PR adds a row.
- Report pages for tools that need a container, a network or a CamCraft checkout (`cl-check`, `machinability`, `camcraft-audit`, the catalog case of `offset-check`): they are not a "run on this repo's own inputs". Their rows link to the issue and give no page.
- A WebAssembly build of `formulas` or `machinability`: `machinability` reads STEP through a container, and `formulas` is a small step but was not needed for the first slice.
- The README "State" column as the source of "what remains": it is written by hand.

**Cost to change.** Status rules are one file (`status.py`) with tests. A new report page is one function in `reports.py` and one line in `REPORTS`. A new tool row needs one `tools.toml` entry.
