# Evaluation site (CamCraftLabs#88)

A static site, built from this repository, so that the maintainers can try each Labs tool without building it. Layout and status rules: [decision](decisions/88-evaluation-site.md).

## Build

You need Rust with the target `wasm32-unknown-unknown`, Python 3.11 or newer, and the GitHub CLI `gh` logged in (it reads the issues and merged pull requests of this repository).

```sh
scripts/site/build.sh target/site       # builds, then checks the output
python3 -I -m unittest discover -s scripts/site -p 'test_*.py'
```

Without `gh`, run `python3 -I scripts/site/fetch_gh.py issues.json` where you have it, and set `SITE_GH_JSON=issues.json`.

## Deploy

CI never deploys. The repository owner's session runs, after review:

```sh
scripts/site/deploy.sh <rsync-target>   # or SITE_DEPLOY_TARGET=<rsync-target>; SITE_DRY_RUN=1 lists only
```

## Pages

| Page | Kind | Source |
|---|---|---|
| index | computed table of the README "Utilities" rows with status, issues, merged PRs and open "Done means" items | README, `gh`, `scripts/site/tools.toml` |
| `nclint-web/` | live: nc-lint as WebAssembly | `crates/nclint-web` |
| `nc-lint/` | report: every rule set on the example program | `rules/`, `crates/nclint-web/web/example.nc` |
| `nc-sim/` | report: the example program and the refused codes on the Tormach 770MX | `machines/`, `data/ncfacts/` |
| `offset-check/` | report: hard cases and seeded faults | `lane/offset-check.toml` without the catalog case |
| `ncfacts/` | report: claims and coverage of each control | `data/ncfacts/` |

Remains: a page for each tool that needs a container or a CamCraft checkout (`cl-check`, `machinability`, `camcraft-audit`, `review-card`), and live pages for more tools.

Every page says "Labs evaluation build - not a released tool" and names the build commit. `scripts/site/check_site.py` fails the build when a link breaks, a page lacks the banner or the commit, or a text file holds a home path, an e-mail address or a host name other than `github.com`.
