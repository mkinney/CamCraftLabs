# hygiene: cheap mechanical checks for CamCraft (CamCraftLabs#56)

Five checks, one script each. They read a CamCraft ref through a private
shared-object clone (`export-tree.sh`), so the CamCraft clone's HEAD, index
and working tree are never touched, and `testdata/` is never checked out.
Nothing is filed on CamCraft by these scripts.

| Check | Script | Finds | Tool |
|---|---|---|---|
| links | `check-lychee.sh` | broken links in `*.md` and `*.html` | lychee |
| spelling | `check-typos.sh` | misspellings in docs and code | typos |
| licences, bans, sources | `check-deny.sh` | licence or source outside policy, duplicate crates | cargo-deny |
| advisories | `check-audit.sh` | RustSec advisories for `Cargo.lock` | cargo-audit |
| semver | `check-semver.sh` | breaking public API change against a baseline | cargo-semver-checks |

Install the tools: `cargo install --locked lychee typos-cli cargo-deny cargo-audit cargo-semver-checks`.

## Run

    hygiene/run-all.sh <camcraft-clone> <ref> <out> [--only lychee,typos,deny,audit,semver] [--baseline-rev REV]

`<out>` gets, per check, `<name>.raw` (tool output), `.err`, `.status`
(exit code), `.secs` (wall time), then `findings.json` in the shared form of
CamCraftLabs#34 (`schema_version` 1, tool names `hygiene-<check>`) and
`summary.json` (count per rule). Run against a PR head with the PR's ref;
semver needs `--baseline-rev` (a tag or a main commit).

`HY_CONFIG=bare` runs the tools with their defaults, to count what the
proposed configs in `config/` remove (lychee then stays offline).
`HY_OFFLINE=1` keeps lychee to local links and anchors.
`HY_SEMVER_RELEASE` (default `minor`) is the release type that semver
checks against; the version number is not used, because a 0.x minor bump
counts as major and turns every lint off.

## Politeness of lychee

`config/lychee.toml`: no retries, duplicate links merged by lychee, two
requests at a time and one at a time to one host, one second between
requests to one host, 10 second timeout, and a disk cache for 7 days. The
cache is kept in `HY_CACHE` (default `~/.cache/camcraftlabs-hygiene`), not
in the throwaway tree. So no URL is asked more than once per run, and a
cached answer is not asked again for a week. Autodesk and HSMWorks hosts
are excluded (clean room: no request, no read).

Reports hold repository paths only: `lib.sh` removes the path of the tree
(logical and physical), of the output directory and of the home directory
(shown as `~`) from every tool output.

## Tests

    python3 -I -m unittest discover -s hygiene/tests
    cargo test -p findings --test hygiene_report

Seeded raw outputs go through `to_findings.py`; the golden report is read by
the `findings` crate, which validates every finding. After a deliberate
change: `python3 -I hygiene/tests/test_to_findings.py --update-golden`.
CI: `.github/workflows/hygiene.yml`.

## Reports

`docs/hygiene-baseline.md`: counts, triage, timing, the lane proposal.
