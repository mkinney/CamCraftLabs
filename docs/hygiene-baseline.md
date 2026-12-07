# Hygiene checks: baseline on CamCraft main (CamCraftLabs#56)

The first run of the five hygiene checks (`hygiene/`) on NeoTech/Camcraft
`main` at commit `7cf7b86ff` (2026-12-06), with the tools' defaults
("bare") and with the configs that we propose (`hygiene/config/`). Each
finding was put in one of three groups: **real** (CamCraft should change
something), **noise** (not a fault), and **config** (a policy entry that
CamCraft's maintainer decides). Nothing was filed on CamCraft.

Tools: lychee 0.24.2, typos-cli, cargo-deny 0.22.2, cargo-audit,
cargo-semver-checks 0.52.0. Times are wall-clock seconds on one laptop.

## Summary

| Check | Bare | Proposed config | Real | Time | Lane |
|---|---|---|---|---|---|
| typos | 5,238 | 67 | 11 (+29 to mark or fix) | 0.4 s | pre-merge |
| cargo-deny (licences, bans, sources) | 740 | 76 | 30 (one fix) | 1.3 s | pre-merge |
| cargo-audit | 19 | 16 | 4 vulnerabilities (1 real, 3 config), 3 yanked | 1.0 s (+ advisory DB fetch) | nightly (and pre-merge on `Cargo.lock` changes) |
| lychee, local links | 456 | 7 | 7 | 0.2 s | pre-merge (offline) |
| lychee, remote links | 16 | 10 | 5 URLs | 6 min 48 s | weekly |
| cargo-semver-checks | 0 (all lints off, see below) | 3 | 3 | 11 min 41 s (9 crates, cold build) | nightly and before a cut |

## typos

Bare run: 5,238 findings, almost all of them words that are right in
CamCraft: the `.mch` file extension (3,210), short index names in code
(`iy`, `iz`, `thi`, `nd`, ...; about 800), commit hashes in the CHANGELOG
tables (`ba1d45f06` read as "ba"), CAM and control words (`collet`,
`HEROS`, `GUD`, `relead`), and authors and journals in citations
(`Shepperd`, `Sandstrom`, `J. Comput. Phys.`). The proposed
`typos.toml` accepts these words, ignores hex hashes, and skips machine
text (`*.cps`, `*.nc`, `*.SBL`, GPU test fixtures).

The 67 that remain:

| Group | Count | Examples | Proposal |
|---|---|---|---|
| Real, CamCraft's own words | 11 | `overruning` (crates/motion/src/machining2d/arc_leads.rs:81); possessives without the apostrophe in test names (`boxs`, `childs`, `entrys`, `familys`, `passs`, `copys`) | fix in one small PR |
| Deliberate, test inputs | 23 | misspelt keys that a test expects CamCraft to refuse (`ofset`, `heigth`, `lenght`, `befroe`, `bakend`, `referense`, `passess`, `Fix!ture`) | mark each line `// typos:ignore-line` (the config already honours it) |
| Quoted text, kept as written | 16 | words in quotations of users and data-sheet titles in RECOMMENDED.md; vendor spellings in docs/research/heidenhain (`RELATIV`, `CONTINOUS`, `POSITON`); German words in a quote | mark, or leave as known |
| Line-break hyphens from PDF text | 6 | `selec- tion`, `interrup- ted` in docs/research/heidenhain | join the words (real, cosmetic) |
| Word pieces and code | 11 | `FEEDed`, `SMALLfactor`, `entit{}` (a plural format), `unparseable` (an accepted spelling) | noise; accept if they come back |

## cargo-deny

Bare run: 763 diagnostics (740 findings once a crate's repeated diagnostics are merged); 640 of them are "licence rejected", because
cargo-deny allows no licence by default. The proposed `deny.toml` allows
the permissive licences in the graph (MIT, Apache-2.0, BSD, ISC, Zlib,
Unicode-3.0, ...). Three licences in our first list were never used
(`CC0-1.0`, `MPL-2.0`, `Unicode-DFS-2016`); they were taken out, so the
list stays exact.

**Owner decides** (in the proposed config, marked):

- 32 crates come from two git sources (the SolidCraft UI crates and the
  solidcore kernel crates). `allow-git` names the two repositories.
- One crate (`solidcraft-look`) carries a brand licence
  (`LicenseRef-SolidCraft-Brand`, for its fonts and logo). One exception
  names it.

**Real.** All 15 workspace crates of CamCraft have no `license` field
(15 "unlicensed" and 15 "no-license-field"; the repository LICENSE is
Apache-2.0). One fix: `license = "Apache-2.0"` in `[workspace.package]`
and `license.workspace = true` in each crate.

**Noise for a gate.** 46 crates are built in two versions
(`multiple-versions = "warn"`). A note, not a fault; worth a trend line
in the nightly report.

## cargo-audit

19 findings on `Cargo.lock`:

| Kind | Count | Triage |
|---|---|---|
| vulnerability | 4 | `url` 2.5.8 (stack overflow in `Url::origin()` on nested `blob:` URLs; fixed in 2.5.9): **real**, a lockfile update. `lz4_flex` 0.7.5 and `quick-xml` 0.22.0 (3 advisories): only through `vtkio`, which the off-by-default `truck` feature of camcraft-kernel pulls for its own bench; the shipped app does not build them. **Config**: `config/audit-ignore`, owner decides. |
| yanked | 3 | `async-executor`, `clipboard-win`, `pin-project-lite`: **real**, a lockfile update. |
| unsound | 4 | `anyhow`, `cgmath`, `rustix`, `tokio`: each is a narrow API (for example `Error::downcast_mut`); real only if CamCraft calls it. Needs a look per crate. |
| unmaintained | 8 | `cgmath`, `chrono`, `paste`, `proc-macro-error`, `ttf-parser`, `zbus_names`, `zvariant`, `zvariant_derive`: notes, most of them transitive. |

The advisory database changes every day without any CamCraft change, so
audit belongs in the nightly lane; a pre-merge run only when a PR changes
`Cargo.lock` keeps PRs from going red for reasons outside them.

## lychee

**Politeness.** One run against the network: 515 unique remote URLs,
retries off, two requests at a time and one at a time to one host, one
second between requests to one host, 10 second timeout, every answer
cached for 7 days (the cache is kept outside the throwaway tree). The
run took 6 min 48 s. An earlier run of the same day was cut off by a
reboot before it wrote its cache, so some URLs may have been asked twice
that day; none more. The bare run and all later runs were offline.
Autodesk and HSMWorks hosts are never asked (clean room).

**Local links.** 456 "file not found", of which 449 are not faults:
Zola site pages link to `@/...` and to static files by their published
path, and the Tera templates hold `{{ ... }}` links; neither can be read
from the source tree. The proposed config leaves site-local links to a
check of the built site (`zola build`, then lychee on the output; a
follow-up), and the link into `testdata/` (not checked out). The 7 that
remain are **real**:

- docs/MACHINE-ONBOARDING.md links to `crates/app/tests/turning_profile.rs`
  twice; the file is not there any more.
- RECOMMENDED.md links to two images (`3024-before.png`,
  `3024-after.png`) that are not in the repository.
- RECOMMENDED.md links three times to a file on a local Windows drive of
  a contributor (not reachable, and a private path in a public file; the
  path is not repeated here).

**Remote links.** 16 errors. 6 are `403 Forbidden` from sites that
refuse any automated client (haascnc.com, studylib.net, an Intel download
page): **config**, excluded in the proposal. The 10 that remain (8 URLs):

- 404: `github.com/qoomon/conventional-commits` (README.md and
  docs/process/release.md), a Sodick page in RECOMMENDED.md, three
  HEIDENHAIN manual PDFs in docs/research/heidenhain/inventory.md (new
  document numbers replace them): **real**.
- TLS handshake refused (two manual links on one host, one of them linked
  twice) and one connection failure: **unknown**; a weekly run shows whether they stay down.

## cargo-semver-checks

**Finding about the tool.** Run with its defaults, cargo-semver-checks
reads the version numbers: CamCraft 0.29 to 0.30 is a 0.x minor bump,
which Cargo treats as a major change, so all 279 lints were skipped and
every crate passed. The script now checks against a fixed release type
(`HY_SEMVER_RELEASE`, default `minor`), so a breaking change is reported
whatever the version says.

Run on `main` against the tag `v0.30.0` (the last cut), for 9 library
crates (`config/semver-packages`): 7 crates pass all 208 lints that apply
(71 more do not apply to a minor release). 3 breaking changes since
v0.30.0, all **real** in the sense that a caller's code can stop
compiling. Each must be named in the next release notes, or the type
marked `#[non_exhaustive]` before more fields come:

- camcraft-post: the public struct `AxisLimits` has a new public field
  `stroke` (crates/post/src/machine/def.rs:49), and `Dump` has `part_turn`
  (crates/post/src/post/mod.rs:161). A struct literal outside the crate
  no longer compiles.
- camcraft-tools: the exhaustive enum `SteepTaper` has a new variant `Iso`
  (crates/tools/src/connection_code.rs:25). A `match` without a wildcard
  outside the crate no longer compiles.

Each crate takes 60 to 100 s (it builds rustdoc JSON twice), so semver
fits a nightly run, not a pre-merge gate.

## Lanes

| Lane | Checks | Why |
|---|---|---|
| Pre-merge (every PR, under 10 s) | typos, cargo-deny, lychee offline | fast, and a finding is caused by the PR itself |
| Pre-merge, when `Cargo.lock` changes | cargo-audit | a new dependency with an advisory |
| Nightly | cargo-audit, cargo-semver-checks against the last tag | the advisory DB changes by itself; semver takes about a minute per crate |
| Weekly | lychee with the network | polite to other sites; a cached answer holds for 7 days |
| Before a cut | cargo-semver-checks, all public crates | the release notes name every break |

## What we would propose to CamCraft (after the owner's OK)

1. The configs in `hygiene/config/` (typos, deny, lychee, audit-ignore),
   with the owner's yes or no on the entries marked "owner decides".
2. One small PR for the real findings: the `license` field, the
   `overruning` typo and test names, the 3 + 4 broken local links, the
   `url` update and the yanked crates.
3. The lanes above as CI jobs, starting non-blocking.
